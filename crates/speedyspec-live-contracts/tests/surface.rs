//! Every reply shape, the code values, and that secrets never print.

use indexmap::IndexMap;
use speedyspec_live_contracts::{
    LiveCredential, LiveDispatch, LiveGuard, LiveParams, RpcCall, RpcError, RpcId, RpcReply, codes,
    keys, routes,
};
use speedyspec_operation_contracts::Value;

fn map(pairs: Vec<(&str, Value)>) -> Value {
    Value::Map(
        pairs
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect::<IndexMap<_, _>>(),
    )
}

fn s(v: &str) -> Value {
    Value::String(v.to_owned())
}

#[test]
fn result_keeps_a_number_id() {
    let reply = RpcReply::Result {
        id: RpcId::Number(7),
        result: Value::Bool(true),
    };
    assert_eq!(
        reply.to_value(),
        map(vec![
            ("jsonrpc", s("2.0")),
            ("id", Value::Int(7)),
            ("result", Value::Bool(true))
        ])
    );
}

#[test]
fn result_keeps_a_string_id() {
    let reply = RpcReply::Result {
        id: RpcId::String("a".into()),
        result: Value::Null,
    };
    assert_eq!(
        reply.to_value(),
        map(vec![
            ("jsonrpc", s("2.0")),
            ("id", s("a")),
            ("result", Value::Null)
        ])
    );
}

#[test]
fn error_with_a_null_id_omits_absent_data() {
    let reply = RpcReply::Error {
        id: RpcId::Null,
        error: RpcError {
            code: codes::PARSE_ERROR,
            message: "Parse error".into(),
            data: None,
        },
    };
    assert_eq!(
        reply.to_value(),
        map(vec![
            ("jsonrpc", s("2.0")),
            ("id", Value::Null),
            (
                "error",
                map(vec![
                    ("code", Value::Int(-32700)),
                    ("message", s("Parse error"))
                ])
            ),
        ])
    );
}

#[test]
fn error_keeps_its_data() {
    let reply = RpcReply::Error {
        id: RpcId::Number(1),
        error: RpcError {
            code: codes::INVALID_PARAMS,
            message: "Invalid params".into(),
            data: Some(map(vec![("reason", s("site"))])),
        },
    };
    let Value::Map(m) = reply.to_value() else {
        panic!("a map")
    };
    let Some(Value::Map(e)) = m.get("error") else {
        panic!("an error map")
    };
    assert_eq!(e.get("data"), Some(&map(vec![("reason", s("site"))])));
}

#[test]
fn code_values() {
    assert_eq!(
        [
            codes::PARSE_ERROR,
            codes::INVALID_REQUEST,
            codes::METHOD_NOT_FOUND,
            codes::INVALID_PARAMS,
            codes::INTERNAL_ERROR,
            codes::ROUTE_ERROR,
            codes::SESSION_ENDED
        ],
        [-32700, -32600, -32601, -32602, -32603, -32000, -32001]
    );
    assert_eq!(keys::LIVE_DISPATCH, "SpeedySpec\\Live\\Dispatch");
    assert_eq!(keys::LIVE_GUARD, "SpeedySpec\\Live\\Guard");
}

#[test]
fn secrets_never_print() {
    let credential = format!(
        "{:?} {:?} {:?}",
        LiveCredential::Bearer("tok".into()),
        LiveCredential::Cookie("ck".into()),
        LiveCredential::Basic("bs".into())
    );
    assert!(
        !credential.contains("tok") && !credential.contains("ck") && !credential.contains("bs")
    );
    let call = RpcCall {
        id: Some(RpcId::Number(1)),
        method: "users".into(),
        params: LiveParams {
            body: Some(s("hunter2")),
            ..LiveParams::default()
        },
    };
    assert!(!format!("{call:?}").contains("hunter2"));
}

#[test]
fn ports_are_object_safe() {
    fn _d(_: &dyn LiveDispatch) {}
    fn _g(_: &dyn LiveGuard) {}
}

#[test]
fn live_routes_are_admin_route_names() {
    assert_eq!(routes::LIVE_ROUTE, "ss-admin-api/live");
    assert_eq!(routes::LIVE_FRAME_ROUTE, "ss-admin-api/live-frame");
    assert_eq!(routes::LIVE_FEATURE, "live");
}
