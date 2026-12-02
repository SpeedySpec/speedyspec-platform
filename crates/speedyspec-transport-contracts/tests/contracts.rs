//! Transport names, port object safety and exposure errors.

use std::rc::Rc;

use speedyspec_operation_contracts::*;
use speedyspec_transport_contracts::*;

#[test]
fn transport_names_are_lowercase_and_internal_is_reserved() {
    assert_eq!(TransportName::parse("rest").unwrap().as_str(), "rest");
    assert!(TransportName::parse("json-rpc2").is_ok());
    for bad in ["", "REST", "x_rpc", "a/b", "internal"] {
        assert!(TransportName::parse(bad).is_err(), "{bad}");
    }
}

#[test]
#[allow(clippy::type_complexity)]
fn ports_are_object_safe() {
    fn takes(
        _: Option<&dyn Transport>,
        _: Option<&dyn BindingStore>,
        _: Option<&dyn ExposureLookup>,
        _: Option<&dyn Authenticator<String>>,
        _: Option<&dyn Codec<String, String>>,
        _: Option<&dyn TransportHooks>,
        _: Option<&dyn StageHooks>,
    ) {
    }
    takes(None, None, None, None, None, None, None);
    let _ = Rc::new(DecodedCall {
        operation: "a/b".into(),
        input: Value::Null,
        requested_fields: None,
    });
}

#[test]
fn exposure_errors_name_the_operation_and_transport() {
    let e = ExposureError::OutsideRestriction {
        operation: "a/b".into(),
        transport: "xmlrpc".into(),
    };
    assert!(e.to_string().contains("a/b") && e.to_string().contains("xmlrpc"));
}

#[test]
fn unbind_removes_one_binding() {
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    #[derive(Default)]
    struct Store(RefCell<BTreeMap<(String, String), Value>>);

    impl BindingStore for Store {
        fn bind(&self, operation: &str, transport: &str, config: Value) {
            self.0
                .borrow_mut()
                .insert((operation.into(), transport.into()), config);
        }
        fn binding(&self, operation: &str, transport: &str) -> Option<Value> {
            self.0
                .borrow()
                .get(&(operation.to_owned(), transport.to_owned()))
                .cloned()
        }
        fn bindings(&self) -> Vec<(String, String, Value)> {
            self.0
                .borrow()
                .iter()
                .map(|((o, t), v)| (o.clone(), t.clone(), v.clone()))
                .collect()
        }
        fn unbind(&self, operation: &str, transport: &str) {
            self.0
                .borrow_mut()
                .remove(&(operation.to_owned(), transport.to_owned()));
        }
    }

    let store = Store::default();
    store.bind("a/b", "rest", Value::Null);
    store.bind("a/b", "xmlrpc", Value::Null);
    store.bind("c/d", "rest", Value::Null);
    store.unbind("a/b", "rest");
    store.unbind("x/y", "rest");
    let left: Vec<(String, String)> = store
        .bindings()
        .into_iter()
        .map(|(o, t, _)| (o, t))
        .collect();
    assert_eq!(
        left,
        [
            ("a/b".to_owned(), "xmlrpc".to_owned()),
            ("c/d".to_owned(), "rest".to_owned())
        ]
    );
    assert!(store.binding("a/b", "rest").is_none());
}
