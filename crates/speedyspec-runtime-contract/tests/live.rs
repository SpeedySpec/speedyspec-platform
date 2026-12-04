//! The credential rides in a `bearer.` subprotocol and never reaches the app.

use speedyspec_runtime_contract::live::{app_protocols, bearer_from_protocols};

#[test]
fn bearer_is_found_beside_the_subprotocol() {
    assert_eq!(
        bearer_from_protocols(["ss-jsonrpc.v1", "bearer.eyJ.a-b_c.d"]),
        Some("eyJ.a-b_c.d")
    );
}

#[test]
fn an_empty_or_malformed_bearer_is_none() {
    assert_eq!(bearer_from_protocols(["bearer."]), None);
    assert_eq!(bearer_from_protocols(["bearer.a b"]), None);
}

#[test]
fn app_protocols_drop_credentials() {
    assert_eq!(
        app_protocols(["bearer.x", "ss-jsonrpc.v1"]),
        vec!["ss-jsonrpc.v1"]
    );
}

#[test]
fn constants_match_the_contract() {
    use speedyspec_runtime_contract::live::*;
    assert_eq!((SUBPROTOCOL, BEARER_PREFIX), ("ss-jsonrpc.v1", "bearer."));
    assert_eq!(MAX_MESSAGE, 1 << 20);
    assert_eq!(
        (close::RESTART, close::UNAUTHORIZED, close::FORBIDDEN),
        (1012, 4401, 4403)
    );
}
