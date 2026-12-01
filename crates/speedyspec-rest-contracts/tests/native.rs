//! Native routes: Rust routes the REST server asks before operation routing, and the REST transport's name.

use std::cell::RefCell;
use std::rc::Rc;

use speedyspec_operation_contracts::{Caller, Identity, Value};
use speedyspec_rest_contracts::{
    NativeRoutes, REST, RestMethod, RestRequest, RestResponse, SharedRequest,
};

struct Nobody;
impl Identity for Nobody {
    fn can(&self, _: Option<u64>, _: &str, _: &[Value]) -> bool {
        false
    }
}

/// Answers `/acme/v1/ping` only.
struct Ping;
impl NativeRoutes for Ping {
    fn answer(&self, request: &SharedRequest, _: &Caller) -> Option<RestResponse> {
        (request.borrow().path == "/acme/v1/ping").then(|| RestResponse::ok(Value::from("pong")))
    }
}

#[test]
fn rest_names_the_rest_transport() {
    assert_eq!(REST, "rest");
}

#[test]
fn native_routes_answer_or_pass() {
    let routes: Rc<dyn NativeRoutes> = Rc::new(Ping);
    let caller = Caller::new(None, REST, Rc::new(Nobody));
    let ping: SharedRequest = Rc::new(RefCell::new(RestRequest::new(
        RestMethod::Get,
        "/acme/v1/ping",
    )));
    let other: SharedRequest = Rc::new(RefCell::new(RestRequest::new(
        RestMethod::Get,
        "/acme/v1/other",
    )));
    assert_eq!(
        routes.answer(&ping, &caller).map(|r| r.data),
        Some(Value::from("pong"))
    );
    assert!(routes.answer(&other, &caller).is_none());
}
