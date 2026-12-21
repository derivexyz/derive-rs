#![allow(clippy::unwrap_used)]
use bigdecimal::{BigDecimal, FromPrimitive};
use derive_rs::{
    actions::{MAX_BATCH_ITEMS, ReplaceArgs, validate_batch_len, validate_batch_order},
    models::{
        BatchCancelRequest, BatchCancelStatus, BatchOrderStatus, Direction, GetInstrumentRequest,
        GetTickerRequest, OrderType, TimeInForce, TriggerType,
    },
    types::ClientError,
};
mod common;

fn post_only() -> ReplaceArgs {
    ReplaceArgs::builder()
        .instrument_name("ETH-PERP".to_string())
        .amount(1)
        .limit_price(1)
        .direction(Direction::Buy)
        .order_type(OrderType::Limit)
        .time_in_force(TimeInForce::PostOnly)
        .build()
}

fn rejection(index: usize, args: &ReplaceArgs) -> String {
    match validate_batch_order(index, args) {
        Err(ClientError::InvalidOrder(msg)) => msg,
        other => panic!("expected InvalidOrder, got {other:?}"),
    }
}

#[test]
fn a_post_only_limit_order_is_valid() {
    assert!(validate_batch_order(0, &post_only()).is_ok());
    let mut not_reduce_only = post_only();
    not_reduce_only.reduce_only = Some(false);
    assert!(validate_batch_order(0, &not_reduce_only).is_ok());
}

#[test]
fn each_forbidden_field_is_rejected_by_index() {
    let mut gtc = post_only();
    gtc.time_in_force = TimeInForce::Gtc;
    let mut market = post_only();
    market.order_type = OrderType::Market;
    let mut reduce_only = post_only();
    reduce_only.reduce_only = Some(true);
    let mut trigger = post_only();
    trigger.trigger_type = Some(TriggerType::Stoploss);
    let mut algo = post_only();
    algo.algo_num_slices = Some(2);

    for (args, why) in [
        (gtc, "time_in_force"),
        (market, "order_type"),
        (reduce_only, "reduce_only"),
        (trigger, "trigger"),
        (algo, "algo"),
    ] {
        let msg = rejection(7, &args);
        assert!(msg.contains("index=7") && msg.contains(why), "{msg}");
    }
}

#[test]
fn batch_length_is_bounded() {
    assert!(validate_batch_len(0).is_err());
    assert!(validate_batch_len(1).is_ok());
    assert!(validate_batch_len(MAX_BATCH_ITEMS).is_ok());
    assert!(validate_batch_len(MAX_BATCH_ITEMS + 1).is_err());
}

#[tokio::test]
async fn test_ws_batch_place_replace_then_batch_cancel() {
    let ws_client = common::get_test_ws_client().await;
    ws_client.login().await.expect("Login failed");

    let instrument_name = "ETH-PERP".to_string();
    let ticker = ws_client
        .rpc()
        .market_data()
        .get_ticker(
            GetTickerRequest::builder()
                .instrument_name(instrument_name.clone())
                .try_into()
                .unwrap(),
        )
        .await
        .unwrap();
    let instrument = ws_client
        .rpc()
        .market_data()
        .get_instrument(
            GetInstrumentRequest::builder()
                .instrument_name(instrument_name.clone())
                .try_into()
                .unwrap(),
        )
        .await
        .unwrap();

    let bid = |offset: f64| {
        ReplaceArgs::builder()
            .instrument_name(instrument_name.clone())
            .amount(instrument.minimum_amount.clone())
            .limit_price(ticker.i.clone() * BigDecimal::from_f64(offset).unwrap())
            .direction(Direction::Buy)
            .order_type(OrderType::Limit)
            .time_in_force(TimeInForce::PostOnly)
            .build()
    };

    // Two bids well below the index so they rest rather than cross.
    let placed = ws_client.orders().batch(vec![bid(0.95), bid(0.9)]).await;
    let placed = placed.unwrap_or_else(|e| panic!("batch failed: {e:?}"));
    assert_eq!(placed.orders.len(), 2);
    for result in &placed.orders {
        assert_eq!(result.status, BatchOrderStatus::Open, "{result:?}");
    }
    let first = placed.orders[0].order_id.unwrap();
    let second = placed.orders[1].order_id.unwrap();

    let mut requote = bid(0.94);
    requote.order_id_to_cancel = Some(first);
    let replaced = ws_client.orders().batch(vec![requote]).await;
    let replaced = replaced.unwrap_or_else(|e| panic!("batch replace failed: {e:?}"));
    assert_eq!(replaced.orders.len(), 1);
    let replacement = &replaced.orders[0];
    assert_eq!(
        replacement.status,
        BatchOrderStatus::Open,
        "{replacement:?}"
    );
    assert_eq!(replacement.cancelled_order_id, Some(first));

    let cancels: Vec<BatchCancelRequest> = [replacement.order_id.unwrap(), second]
        .into_iter()
        .map(|order_id| BatchCancelRequest {
            instrument_name: instrument_name.clone(),
            order_id,
        })
        .collect();
    let cancelled = ws_client.orders().batch_cancel(cancels).await.unwrap();
    assert_eq!(cancelled.cancels.len(), 2);
    for result in &cancelled.cancels {
        assert_eq!(result.status, BatchCancelStatus::Cancelled, "{result:?}");
    }
}
