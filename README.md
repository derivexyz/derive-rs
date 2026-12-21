<div align="center">

[![Derive Protocol](https://github.com/derivexyz/derive-rs/raw/master/header.png)](https://derive.xyz)


[![Crates.io](https://img.shields.io/crates/v/derive-rs.svg)](https://crates.io/crates/derive-rs)
[![Tests](https://github.com/derivexyz/derive-rs/actions/workflows/common.yaml/badge.svg)](https://github.com/derivexyz/derive-rs/actions/workflows/common.yaml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://github.com/derivexyz/derive-rs/blob/master/LICENSE.md)

**Official Rust SDK for the Derive Protocol**

A type-safe, async Rust client for trading, market data, account management, RFQs, and protocol interactions over WebSocket.

[Documentation](https://v3.docs.derive.xyz/) ·
[Examples](#examples) ·
[API coverage](#api-coverage) ·
[Contributing](#contributing)

</div>

---

## Installation

```bash
cargo add derive-rs
```

## Quick start

### Public market data

```rust
// examples/get_all_instruments.rs
use derive_rs::{
    Environment, WsClient,
    models::{AssetType, GetAllInstrumentsRequest},
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = WsClient::new_public(Environment::Testnet).await?;

    let params = GetAllInstrumentsRequest::builder()
        .expired(false)
        .instrument_type(AssetType::Option)
        .try_into()?;

    let instruments = client
        .rpc()
        .market_data()
        .get_all_instruments(params)
        .await?;

    println!("Available instruments: {:#?}", instruments);
    Ok(())
}

```

### Authenticated trading

```rust
// examples/simple_order.rs
use bigdecimal::BigDecimal;
use derive_rs::{
    WsClient,
    actions::OrderArgs,
    models::{CancelOrderRequest, Direction, OrderType, TimeInForce},
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing::subscriber::set_global_default(
        tracing_subscriber::FmtSubscriber::builder()
            .with_max_level(tracing::Level::INFO)
            .finish(),
    )?;
    let client = WsClient::from_env().await?;

    client.login().await?;

    let order = OrderArgs::builder()
        .instrument_name("HYPE-PERP".to_string())
        .amount(BigDecimal::from(1))
        .limit_price(BigDecimal::from(50))
        .direction(Direction::Buy)
        .order_type(OrderType::Limit)
        .time_in_force(TimeInForce::Gtc)
        .build();

    let result = client.orders().place(order).await?;

    println!("Order placed successfully.");

    tokio::time::sleep(std::time::Duration::from_secs(1)).await;

    let cancel_params = CancelOrderRequest::builder()
        .order_id(result.order.order_id)
        .instrument_name("HYPE-PERP".to_string())
        .subaccount_id(client.subaccount_id.unwrap())
        .try_into()?;
    let cancel_result = client.orders().cancel_order(cancel_params).await;
    match cancel_result {
        Ok(_) => {
            println!("Order cancelled!");
        }
        Err(_err) => {
            println!("Order cancellation failed.");
        }
    }
    Ok(())
}

```

### Batch orders

`client.orders().batch()` signs and sends up to 1000 post-only limit orders in one `private/batch_order` request. An order that sets `order_id_to_cancel` or `nonce_to_cancel` replaces that order, so a whole quote ladder can be moved in a single round trip. `client.orders().batch_cancel()` cancels many orders the same way. The batch is checked locally before signing, and a batch that breaks the endpoint's rules returns `ClientError::InvalidOrder` naming the order's index. Every order and cancel comes back with its own status: an `Ok` batch can still contain rejected orders.

```rust
// examples/batch_order.rs
use bigdecimal::{BigDecimal, FromPrimitive};
use derive_rs::{
    WsClient,
    actions::ReplaceArgs,
    models::{
        BatchCancelRequest, Direction, GetInstrumentRequest, GetTickerRequest, OrderType,
        TimeInForce,
    },
};

const INSTRUMENT: &str = "ETH-PERP";

fn bid(amount: &BigDecimal, price: BigDecimal) -> ReplaceArgs {
    ReplaceArgs::builder()
        .instrument_name(INSTRUMENT.to_string())
        .amount(amount.clone())
        .limit_price(price)
        .direction(Direction::Buy)
        .order_type(OrderType::Limit)
        .time_in_force(TimeInForce::PostOnly)
        .build()
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = WsClient::from_env().await?;
    client.login().await?;

    let index_price = client
        .rpc()
        .market_data()
        .get_ticker(
            GetTickerRequest::builder()
                .instrument_name(INSTRUMENT.to_string())
                .try_into()?,
        )
        .await?
        .i;
    let amount = client
        .rpc()
        .market_data()
        .get_instrument(
            GetInstrumentRequest::builder()
                .instrument_name(INSTRUMENT.to_string())
                .try_into()?,
        )
        .await?
        .minimum_amount;
    let below_index = |fraction: f64| -> Result<BigDecimal, Box<dyn std::error::Error>> {
        let fraction = BigDecimal::from_f64(fraction).ok_or("bad fraction")?;
        Ok(&index_price * fraction)
    };

    // Batch orders must be post-only limit orders. Every result carries its own status:
    // an `Ok` batch can still hold rejected orders.
    let placed = client
        .orders()
        .batch(vec![
            bid(&amount, below_index(0.95)?),
            bid(&amount, below_index(0.90)?),
        ])
        .await?;
    for order in &placed.orders {
        println!("placed {:?}: {:?}", order.order_id, order.status);
    }

    // An order with `order_id_to_cancel` replaces that order within the batch.
    let first = placed.orders[0]
        .order_id
        .ok_or("first order was not placed")?;
    let mut requote = bid(&amount, below_index(0.94)?);
    requote.order_id_to_cancel = Some(first);
    let replaced = client.orders().batch(vec![requote]).await?;
    let new_first = replaced.orders[0]
        .order_id
        .ok_or("replacement was not placed")?;
    println!("replaced {first} with {new_first}");

    let mut cancels = vec![BatchCancelRequest {
        instrument_name: INSTRUMENT.to_string(),
        order_id: new_first,
    }];
    if let Some(second) = placed.orders[1].order_id {
        cancels.push(BatchCancelRequest {
            instrument_name: INSTRUMENT.to_string(),
            order_id: second,
        });
    }
    let cancelled = client.orders().batch_cancel(cancels).await?;
    for cancel in &cancelled.cancels {
        println!("cancelled {}: {:?}", cancel.order_id, cancel.status);
    }

    Ok(())
}

```

### Streaming market data

```rust
// examples/ws_stream_ticker.rs
mod common;
use derive_rs::{models::TickerSlimNotification, types::ExternalEvent};
use tokio_stream::{StreamExt, wrappers::BroadcastStream};

use crate::common::get_test_ws_client;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ws_client = get_test_ws_client().await;

    let mut eth_ticker_stream: BroadcastStream<TickerSlimNotification> = ws_client
        .subscriptions()
        .market_data()
        .ticker_slim("ETH-USDC", "100")
        .await?;

    loop {
        tokio::select! {
            Some(eth_ticker) = eth_ticker_stream.next() => {
                match eth_ticker {
                    Ok(ticker) => println!("ETH Ticker: {:?}", ticker),
                    Err(e) => {
                        eprintln!("Error receiving ETH ticker: {:?}", e);
                        break; // Exit the loop on error
                    }
                }
            }
            event = ws_client.run_till_event() => {
                match event {
                    ExternalEvent::Connected => {
                        let _ = ws_client.login().await;
                        let _ = ws_client.resubscribe_all().await;
                        println!("WebSocket connected and resubscribed to all channels.");
                    }
                    ExternalEvent::Disconnected => {
                        println!("WebSocket disconnected");
                    }
                    ExternalEvent::Exited => {
                        println!("WebSocket exited");
                        break;
                    }
                }
            }
        }
    }

    Ok(())
}

```

## API design

### Signable Actions 

The SDK groups functionality by signing domain rather than exposing a single flat client API.

```rust
// Orders
client.orders().place(order_args).await?;
client.orders().replace(replace_args).await?;
client.orders().batch(vec![replace_args]).await?;
client.orders().batch_cancel(cancels).await?;

// RFQs
client.rfqs().send_rfq(rfq_request).await?;
client.rfqs().execute_best_quote(quote_args).await?;

// Fund movements
client.fund_movements().deposit(deposit_args).await?;
client.fund_movements().withdraw(withdraw_args).await?;

// Session keys
client.session_keys().add(session_key_args).await?;
```

Signable actions use typed argument structures and EIP-712 signing.

```rust
use derive_rs::actions::{ExecuteQuoteArgs, OrderArgs, ReplaceArgs};
```

### RPC requests

The SDK provides typed RPC requests for market data, account management, and other protocol interactions. Every RPC request is strongly typed and returns a typed response.

The RPC client is accessible via `client.rpc()` and is grouped by namespace.



## Capabilities

| Area | Supported functionality |
|---|---|
| Market data | Instruments, order books, trades, tickers |
| Streaming | Public and private WebSocket subscriptions |
| Orders | Place, replace, cancel, post-only and reduce-only orders; batch place, replace and cancel |
| RFQ | Create RFQs, submit quotes, execute quotes |
| Accounts | Subaccounts, positions, collateral and balances |
| Authentication | Wallet authentication and session keys |
| Risk controls | Cancel-on-disconnect and market-maker protection |
| Fund movements | Deposits, withdrawals and transfers |

The client also handles WebSocket heartbeats, reconnection, and subscription recovery.

## Examples

The repository contains runnable examples and integration tests covering common workflows.

| Example | Description |
|---|---|
| [`get_all_currencies`](examples/get_all_currencies.rs) | Fetch supported currencies and ERC-20 details |
| [`ws_stream_tickers`](examples/ws_stream_tickers.rs) | Stream ticker updates for multiple instruments |
| [`ws_rfq_subscriber`](examples/ws_rfq_subscriber.rs) | Subscribe to RFQ updates |
| [`order_lifecycle`](tests/order_lifecycle.rs) | Create, replace, and cancel orders |
| [`batch_order`](examples/batch_order.rs) | Place, replace, and cancel orders in batches |
| [`rfq`](tests/rfq.rs) | End-to-end RFQ workflow |

Run an example with:

```bash
cargo run --example ws_stream_tickers
```

## API coverage

<details>
<summary><strong>Market data RPC</strong></summary>

- `get_all_instruments`
- `get_instrument`
- `get_all_currencies`
- `get_ticker`
- `get_orderbook`
- `get_trade_history`

</details>

<details>
<summary><strong>Trading RPC</strong></summary>

- `order`
- `batch_order`
- `replace_order`
- `cancel_order`
- `cancel_all_orders`
- `get_order`
- `get_open_orders`

</details>

<details>
<summary><strong>RFQ RPC</strong></summary>

- `send_rfq`
- `poll_rfqs`
- `send_quote`
- `execute_best_quote`
- `cancel_batch_rfqs`

</details>

<details>
<summary><strong>Account RPC</strong></summary>

- `get_subaccount`
- `get_subaccounts`
- `get_positions`
- `get_collateral`
- `set_cancel_on_disconnect`

</details>

<details>
<summary><strong>Public subscriptions</strong></summary>

- `ticker`
- `ticker_slim`
- `orderbook`
- `trades`
- `instrument`

</details>

<details>
<summary><strong>Private subscriptions</strong></summary>

- `orders`
- `positions`
- `account_summary`
- `trades`
- `rfqs`

</details>

## Configuration

`WsClient::from_env()` reads client configuration from environment variables.

```rust
// examples/env_login.rs
use derive_rs::WsClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = WsClient::from_env().await?;

    client.login().await?;

    Ok(())
}

```

The current client expects:

```text
DERIVE_PRIVATE_KEY
DERIVE_WALLET
DERIVE_SUBACCOUNT_ID
DERIVE_ENVIRONMENT
```

## Environments

| Environment | WebSocket URL | Network |
|---|---|---|
| Testnet | `wss://testnet.api.derive.xyz/v3/ws` | Sepolia |
| Mainnet | `wss://api.derive.xyz/v3/ws` | Ethereum |
| Custom { network, ws_url, rpc_url } | Supplied WebSocket URL | Selected network |

Use `Environment::Custom` to supply a complete WebSocket URL and optionally an
Ethereum RPC URL, while selecting Mainnet or Testnet signing and contract settings:

```text
Environment::Custom {
    network: Network::Testnet,
    ws_url: "ws://localhost:8080/v3/ws".into(),
    rpc_url: Some("http://localhost:8545".into()),
}
```

Both `Environment` and `Network` are exported from `derive_rs`. Set `rpc_url` to
`None` to use the selected network's default Ethereum RPC. A deposit's
`DepositArgs::builder().rpc_provider(...)` overrides the environment's RPC URL.
`Environment::default()` remains Testnet.

## Architecture

```text
Your application
      │
      ▼
┌───────────────────────────────────────┐
│              derive-rs                │
│                                       │
│  Actions       RPC      Subscriptions │
│  (signing)  (request)     (streaming) │
│                                       │
│          WebSocket client             │
└──────────────────┬────────────────────┘
                   │
                   ▼
          Derive Protocol API
```

## Testing

```bash
cargo test
```

Run a specific test:

```bash
cargo test order_lifecycle
```

Enable debug logging:

```bash
RUST_LOG=debug cargo test
```

## Development

```bash
git clone https://github.com/derivexyz/derive-rs.git
cd derive-rs

make build
make test
make fmt
make lint
```

## Contributing

Any issues and feature requests can be submitted via GitHub issues. Pull requests are welcome!

1. Fork the repository.
2. Create a feature branch.
3. Make and test your changes.
4. Push the branch.
5. Open a pull request into `dev` branch.
6. The PR will be reviewed and merged by the maintainers.

## Resources

- [Derive](https://derive.xyz)
- [Protocol documentation](https://docs.derive.xyz)
- [Rust API documentation](https://docs.rs/derive-rs)
- [Discord](https://discord.gg/derive)
- [X / Twitter](https://twitter.com/derivexyz)

## License

Licensed under the MIT License. See [LICENSE](LICENSE).

## Disclaimer

This software is provided as-is, without warranty. Trading derivatives involves substantial risk of loss.

