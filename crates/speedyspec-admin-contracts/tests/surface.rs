//! The admin contracts' surface: identifiers validate, the menu and the "not available yet" reply keep the shapes the
//! detached admin reads, and every port stays object-safe.

use speedyspec_admin_contracts::{
    AdminPath, ContractId, MenuEntry, MenuSource, MenuTree, PageCapabilityFilter, PageDataSource,
    PageRegistry, PlainRouteHandler, RouteName, RouteRegistry, unavailable_reply, with_unavailable,
};
use speedyspec_operation_contracts::Value;

fn path(p: &str) -> AdminPath {
    AdminPath::new(p).unwrap()
}

#[test]
fn ids_validate() {
    assert!(AdminPath::new("").is_err());
    assert!(AdminPath::new("/x.php").is_err());
    assert!(AdminPath::new("a b").is_err());
    assert!(AdminPath::new("admin.php?page=acme").is_ok());
    assert!(ContractId::new("core/settings-general").is_ok());
    assert!(ContractId::new("Core/x").is_err());
    assert!(ContractId::new("core").is_err());
    assert!(RouteName::new("ss-admin-api/router").is_ok());
    assert!(RouteName::new("wp/router").is_err());
    assert!(RouteName::new("ss-admin-api/").is_err());
}

#[test]
fn menu_tree_shape() {
    let tree = MenuTree(vec![MenuEntry {
        path: path("index.php"),
        label: "Dashboard".into(),
        icon: Some("dashicons-dashboard".into()),
        count: None,
        capability: "read".into(),
        position: Some(2.0),
        children: vec![MenuEntry {
            path: path("update-core.php"),
            label: "Updates".into(),
            icon: None,
            count: Some(3),
            capability: "update_core".into(),
            position: None,
            children: vec![],
        }],
    }]);
    let child = Value::map([
        ("path", Value::from("update-core.php")),
        ("label", Value::from("Updates")),
        ("icon", Value::Null),
        ("count", Value::Int(3)),
        ("children", Value::List(vec![])),
    ]);
    let want = Value::List(vec![Value::map([
        ("path", Value::from("index.php")),
        ("label", Value::from("Dashboard")),
        ("icon", Value::from("dashicons-dashboard")),
        ("count", Value::Null),
        ("children", Value::List(vec![child])),
    ])]);
    assert_eq!(tree.to_value(), want);
}

#[test]
fn unavailable_reply_shape() {
    let reply = unavailable_reply("users");
    assert_eq!(reply.status, 501);
    assert_eq!(
        reply.body,
        Value::map([
            ("code", Value::from("ss_admin_unavailable")),
            (
                "message",
                Value::from("This part of the admin is not available yet.")
            ),
            (
                "data",
                Value::map([("status", Value::Int(501)), ("area", Value::from("users"))])
            ),
        ])
    );
}

#[test]
fn with_unavailable_appends() {
    let body = Value::map([("rows", Value::List(vec![]))]);
    let body = with_unavailable(body, &["users"]);
    let body = with_unavailable(body, &["comments", "users"]);
    assert_eq!(
        body,
        Value::map([
            ("rows", Value::List(vec![])),
            (
                "unavailable",
                Value::List(vec![Value::from("users"), Value::from("comments")])
            ),
        ])
    );
}

#[test]
fn ports_are_object_safe() {
    fn _pages(_: &dyn PageRegistry) {}
    fn _routes(_: &dyn RouteRegistry) {}
    fn _menu(_: &dyn MenuSource) {}
    fn _plain(_: &dyn PlainRouteHandler) {}
    fn _data(_: &dyn PageDataSource) {}
    fn _cap(_: &dyn PageCapabilityFilter) {}
}
