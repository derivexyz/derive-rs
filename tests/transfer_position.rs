use bigdecimal::BigDecimal;
use derive_rs::{
    actions::TransferPositionsArgs,
    models::{Direction, GetPositionsRequest, GetSubaccountsRequest, PricedLegParamsAndResponse},
    ws_client::WsClient,
};
use std::str::FromStr;

mod common;

const INSTRUMENT: &str = "ETH-PERP";

async fn perp_amount(ws_client: &WsClient, subaccount_id: u64) -> BigDecimal {
    let params = GetPositionsRequest::builder()
        .subaccount_id(subaccount_id)
        .try_into()
        .expect("Failed to build GetPositionsRequest");
    ws_client
        .rpc()
        .subaccounts()
        .get_positions(params)
        .await
        .expect("Failed to get positions")
        .positions
        .into_iter()
        .find(|p| p.instrument_name == INSTRUMENT)
        .map(|p| BigDecimal::from_str(&p.amount).expect("Failed to parse position amount"))
        .unwrap_or_default()
}

#[tokio::test]
async fn test_transfer_position() {
    let ws_client = common::get_test_ws_client().await;
    ws_client.login().await.expect("Failed to login");
    let _subaccount_a = ws_client.subaccount_id.unwrap();
    let wallet = ws_client.derive_wallet.clone().unwrap();

    let get_sub_params = GetSubaccountsRequest::builder()
        .wallet(wallet)
        .try_into()
        .expect("Failed to build GetSubaccountsRequest");

    let subaccounts = ws_client
        .rpc()
        .subaccounts()
        .get_subaccounts(get_sub_params)
        .await
        .expect("Failed to get subaccounts");

    let from_subaccount_id = subaccounts.subaccount_ids[1];
    let to_subaccount_id = subaccounts.subaccount_ids[2];

    // The venue rejects a transfer that grows the position on both sides, and a fixed direction
    // accumulates a position across runs until it does. Trade so that one side always shrinks.
    let zero = BigDecimal::from(0);
    let from_amount = perp_amount(&ws_client, from_subaccount_id).await;
    let maker_direction = if from_amount < zero {
        Direction::Buy
    } else if from_amount > zero {
        Direction::Sell
    } else if perp_amount(&ws_client, to_subaccount_id).await > zero {
        Direction::Buy
    } else {
        Direction::Sell
    };

    let position = PricedLegParamsAndResponse::builder()
        .amount(BigDecimal::from_str("0.01").expect("Failed to parse amount"))
        .direction(Direction::Buy)
        .price(BigDecimal::from_str("1920.0").expect("Failed to parse price"))
        .instrument_name(INSTRUMENT)
        .try_into()
        .expect("Failed to build PricedLegParamsAndResponse");

    let pos_transfer = TransferPositionsArgs::builder()
        .legs(vec![position])
        .from_subaccount_id(from_subaccount_id)
        .to_subaccount_id(to_subaccount_id)
        .maker_direction(maker_direction)
        .max_fee(BigDecimal::from_str("0").expect("Failed to parse max fee"))
        .build();

    println!("Transfer positions args: {:?}", pos_transfer);

    let transfer_result = ws_client
        .fund_movements()
        .transfer_positions(pos_transfer)
        .await;

    assert!(
        transfer_result.is_ok(),
        "Position transfer failed: {:?}",
        transfer_result.err()
    );
}
