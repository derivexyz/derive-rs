//! `send_rpc` serializes a request's params straight into its text. The text must say what the
//! old way said (params made into a `serde_json::Value`, wrapped by `json!`, written out), for a
//! typed request, a `Value` and an empty object.

use std::str::FromStr;

use bigdecimal::BigDecimal;
use derive_rs::models::{CreateOrderRequest, Direction, OrderType, TimeInForce};
use derive_rs::types::RpcRequest;
use serde_json::{Value, json};

fn order() -> CreateOrderRequest {
    CreateOrderRequest {
        instrument_name: "ETH-PERP".into(),
        amount: BigDecimal::from_str("0.512").unwrap(),
        limit_price: BigDecimal::from_str("3000.13").unwrap(),
        direction: Direction::Sell,
        time_in_force: TimeInForce::PostOnly,
        order_type: OrderType::Limit,
        mmp: Some(true),
        label: Some("mm".into()),
        reduce_only: None,
        reject_post_only: Some(true),
        is_atomic_signing: Some(false),
        subaccount_id: 42,
        max_fee: BigDecimal::from(1000u64),
        nonce: "1766000000000000001".into(),
        signature_expiry_sec: 1_900_000_000,
        signer: "0x2c7536e3605d9c16a7a3d7b1898e529396a65c23".into(),
        referral_code: None,
        signature: format!("0x{}", "ab".repeat(65)),
        client: Some("derive-rs".into()),
        reject_timestamp: None,
        trigger_price: None,
        trigger_price_type: None,
        trigger_type: None,
        extra_fee: None,
        algo_duration_sec: None,
        algo_num_slices: None,
        algo_type: None,
    }
}

/// The text the old `send_rpc` wrote for these params.
fn old_way(id: u64, method: &str, params: Value) -> String {
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string()
}

fn parsed(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

#[test]
fn a_typed_request_says_what_its_value_said() {
    let o = order();
    let text = RpcRequest::new(7, "private/order", &o)
        .request_text()
        .unwrap();
    let before = old_way(7, "private/order", serde_json::to_value(&o).unwrap());
    assert_eq!(parsed(&text), parsed(&before));
    // fields left out when empty stay out, numbers as texts stay texts
    let v = parsed(&text);
    assert!(v["params"].get("reduce_only").is_none());
    assert_eq!(v["params"]["limit_price"], "3000.13");
    assert_eq!(v["id"], 7);
    assert_eq!(v["jsonrpc"], "2.0");
}

#[test]
fn a_value_and_an_empty_object_say_what_they_said() {
    let login = json!({"wallet": "0xabc", "timestamp": "1766000000000", "signature": "0x01"});
    let text = RpcRequest::new(1, "public/login", &login)
        .request_text()
        .unwrap();
    assert_eq!(
        parsed(&text),
        parsed(&old_way(1, "public/login", login.clone()))
    );
    // by value as well as by reference
    assert_eq!(
        RpcRequest::new(1, "public/login", login)
            .request_text()
            .unwrap(),
        text
    );
    let empty = RpcRequest::new(2, "public/get_time", json!({}))
        .request_text()
        .unwrap();
    assert_eq!(
        parsed(&empty),
        parsed(&old_way(2, "public/get_time", json!({})))
    );
}
