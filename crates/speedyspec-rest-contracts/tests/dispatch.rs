//! The requests being dispatched: the port a handler reads the whole REST request through, and answers it in full.

use std::cell::RefCell;
use std::rc::Rc;

use speedyspec_operation_contracts::Value;
use speedyspec_rest_contracts::{
    DispatchingRequests, RestMethod, RestRequest, RestResponse, SharedRequest,
};

/// One request in flight, and the answer given to it.
#[derive(Default)]
struct OneRequest {
    request: Option<SharedRequest>,
    answered: RefCell<Option<RestResponse>>,
}

impl DispatchingRequests for OneRequest {
    fn current(&self) -> Option<SharedRequest> {
        self.request.clone()
    }

    fn answer(&self, response: RestResponse) {
        if self.request.is_some() {
            *self.answered.borrow_mut() = Some(response);
        }
    }
}

#[test]
fn a_handler_reads_the_request_and_answers_it() {
    let request: SharedRequest = Rc::new(RefCell::new(RestRequest::new(
        RestMethod::Post,
        "/acme/v1/things",
    )));
    let dispatching = OneRequest {
        request: Some(request),
        ..OneRequest::default()
    };
    let port: &dyn DispatchingRequests = &dispatching;
    assert_eq!(port.current().unwrap().borrow().path, "/acme/v1/things");
    let mut created = RestResponse::ok(Value::from("made"));
    created.status = 201;
    port.answer(created);
    assert_eq!(
        dispatching.answered.borrow().as_ref().map(|r| r.status),
        Some(201)
    );
}

#[test]
fn outside_a_dispatch_there_is_no_request() {
    let idle = OneRequest::default();
    let port: &dyn DispatchingRequests = &idle;
    assert!(port.current().is_none());
    port.answer(RestResponse::ok(Value::Null));
    assert!(idle.answered.borrow().is_none());
}
