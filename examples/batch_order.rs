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
