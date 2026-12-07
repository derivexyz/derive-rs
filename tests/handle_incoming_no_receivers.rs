//! `handle_incoming` on a notification for a subscription that has no receivers left: the route
//! is removed and the call returns. It used to wait forever for the map's write lock while still
//! holding the guard of its own lookup.

use std::sync::Arc;
use std::sync::mpsc;
use std::time::Duration;

use bytes::Bytes;
use dashmap::DashMap;
use derive_rs::types::{DispatchResult, SubscriptionRoute};
use derive_rs::ws_client::handle_incoming;

const CHANNEL: &str = "ticker.ETH-PERP.100";

fn route(result: fn() -> DispatchResult) -> SubscriptionRoute {
    SubscriptionRoute {
        type_name: "test",
        dispatch: Arc::new(move |_| result()),
    }
}

/// Runs `handle_incoming` on its own thread and says whether it returned within five seconds.
fn returns(
    public: &Arc<DashMap<String, SubscriptionRoute>>,
    private: &Arc<DashMap<String, SubscriptionRoute>>,
) -> bool {
    let notification = Bytes::from(format!(
        r#"{{"method":"subscription","params":{{"channel":"{CHANNEL}","data":{{}}}}}}"#
    ));
    let pending = Arc::new(DashMap::new());
    let (public, private) = (Arc::clone(public), Arc::clone(private));
    let (done_tx, done_rx) = mpsc::channel();
    std::thread::spawn(move || {
        handle_incoming(notification, &pending, &public, &private);
        let _ = done_tx.send(());
    });
    done_rx.recv_timeout(Duration::from_secs(5)).is_ok()
}

#[test]
fn a_notification_without_receivers_removes_the_route_and_returns() {
    for private_route in [false, true] {
        let public = Arc::new(DashMap::new());
        let private = Arc::new(DashMap::new());
        let routes = if private_route { &private } else { &public };
        routes.insert(CHANNEL.to_string(), route(|| DispatchResult::NoReceivers));

        assert!(
            returns(&public, &private),
            "handle_incoming did not return (private route: {private_route})"
        );
        assert!(!public.contains_key(CHANNEL) && !private.contains_key(CHANNEL));
    }
}

#[test]
fn a_delivered_notification_keeps_the_route() {
    let public = Arc::new(DashMap::new());
    let private = Arc::new(DashMap::new());
    public.insert(CHANNEL.to_string(), route(|| DispatchResult::Delivered));

    assert!(returns(&public, &private));
    assert!(public.contains_key(CHANNEL));
}
