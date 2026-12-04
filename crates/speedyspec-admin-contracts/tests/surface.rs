//! The admin contracts' surface: identifiers validate, the menu and the "not available yet" reply keep the shapes the
//! detached admin reads, and every port stays object-safe.

use std::collections::BTreeMap;
use std::rc::Rc;

use speedyspec_admin_contracts::{
    AdminCall, AdminContext, AdminError, AdminPath, BulkActions, BulkOutcome, CapturedAsset,
    CapturedAssets, CapturedOutput, ClassicAdmin, ClassicEnvironment, ComponentId,
    ComponentReplacement, ContractId, FormPost, Interrupted, MenuEntry, MenuPlacement, MenuSource,
    MenuTree, OriginPattern, PageCapabilityFilter, PageDataSource, PageRegistry, PlainRouteHandler,
    PrivacyStep, RedirectTarget, Registrar, RouteName, RouteRegistry, ScreenCallback, ScreenEntry,
    ScreenScope, StepEnd, WriteScope, unavailable_reply, with_unavailable,
};
use speedyspec_operation_contracts::Value;
use speedyspec_rest_contracts::RestMethod;

fn path(p: &str) -> AdminPath {
    AdminPath::new(p).unwrap()
}

#[test]
fn ids_validate() {
    assert!(AdminPath::new("").is_err());
    assert!(AdminPath::new("/x.php").is_ok());
    assert!(AdminPath::new("a b").is_ok());
    assert_eq!(AdminPath::new("/x y.php").unwrap().as_str(), "/x y.php");
    assert!(AdminPath::new("admin.php?page=acme").is_ok());
    assert!(ContractId::new("core/settings-general").is_ok());
    assert!(ContractId::new("Core/x").is_err());
    assert!(ContractId::new("core").is_err());
    assert!(RouteName::new("ss-admin-api/router").is_ok());
    assert!(RouteName::new("wp/router").is_err());
    assert!(RouteName::new("ss-admin-api/").is_err());
}

#[test]
fn component_ids_accept_any_non_empty_string() {
    assert!(ComponentId::new("").is_err());
    assert_eq!(ComponentId::new("Acme_Dash").unwrap().as_str(), "Acme_Dash");
    assert!(ComponentId::new("core").is_ok());
    // `parts` stay held to the contract id shape.
    assert!(ContractId::new("core").is_err());
    let replacement = ComponentReplacement {
        contract: ComponentId::new("plain").unwrap(),
        module: "m.js".into(),
        implements: "1.0".into(),
        priority: 10,
    };
    assert_eq!(replacement.contract.as_str(), "plain");
}

#[test]
fn menu_placement_label_is_optional() {
    let placement = MenuPlacement {
        parent: None,
        label: None,
        icon: None,
        position: None,
        current: None,
    };
    assert_eq!(placement.label, None);
}

#[test]
fn screen_callback_receives_screen_and_query() {
    struct Echo(std::cell::RefCell<Option<(String, BTreeMap<String, String>)>>);
    impl ScreenCallback for Echo {
        fn call(
            &self,
            screen_id: &str,
            query: &BTreeMap<String, String>,
        ) -> Result<(), AdminError> {
            *self.0.borrow_mut() = Some((screen_id.to_owned(), query.clone()));
            Ok(())
        }
    }
    let echo = Echo(Default::default());
    let query = BTreeMap::from([("page".to_owned(), "acme".to_owned())]);
    echo.call("toplevel_page_acme", &query).unwrap();
    assert_eq!(
        echo.0.borrow().clone(),
        Some(("toplevel_page_acme".to_owned(), query))
    );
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
        ("icon", Value::from("")),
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

struct Fake;

impl ScreenCallback for Fake {
    fn call(&self, _screen_id: &str, _query: &BTreeMap<String, String>) -> Result<(), AdminError> {
        Ok(())
    }
}

struct FakeScope;

impl ScreenScope for FakeScope {
    fn set_screen(&self) -> Result<(), AdminError> {
        Ok(())
    }
    fn capture_action_stopping(
        &self,
        _: &str,
        _: &[Value],
    ) -> (Vec<CapturedOutput>, Option<Interrupted>) {
        (
            Vec::new(),
            Some(Interrupted::Redirect {
                location: "x".into(),
                status: 302,
            }),
        )
    }
    fn do_action(&self, hook: &str, _: &[Value]) -> Result<String, Interrupted> {
        Ok(hook.to_owned())
    }
    fn capture_action(&self, _: &str, _: &[Value], _: &[&str]) -> Vec<CapturedOutput> {
        vec![CapturedOutput {
            html: "x".into(),
            error: false,
        }]
    }
    fn capture_assets(&self, run: &mut dyn FnMut()) -> CapturedAssets {
        run();
        CapturedAssets {
            scripts: vec![],
            styles: vec![],
            ajaxurl: "/ajax".into(),
        }
    }
    fn call_page(&self, _: &str) -> Result<String, Interrupted> {
        Err(Interrupted::Exited)
    }
    fn exited(&self) -> bool {
        true
    }
}

impl ClassicEnvironment for Fake {
    fn enter(
        &self,
        _: &ScreenEntry,
        _: Option<&FormPost>,
    ) -> Result<Box<dyn ScreenScope>, AdminError> {
        Ok(Box::new(FakeScope))
    }
}

impl ClassicAdmin for Fake {
    fn plugin_page_hook(&self, page: &str, _: &str) -> Option<String> {
        Some(page.to_owned())
    }
    fn user_can_access(&self, _: &AdminPath, user: Option<u64>) -> bool {
        user.is_some()
    }
    fn page_title(&self) -> String {
        "T".into()
    }
    fn page_parent(&self) -> Option<String> {
        None
    }
    fn resolve_legacy(&self, _: &str, _: Option<u64>) -> Option<Value> {
        None
    }
    fn importer_screen(&self, _: &str) -> Option<Value> {
        None
    }
}

#[test]
fn classic_ports_are_object_safe_and_callable() {
    let callback: &dyn ScreenCallback = &Fake;
    assert_eq!(callback.call("dashboard", &BTreeMap::new()), Ok(()));

    let env: &dyn ClassicEnvironment = &Fake;
    let entry = ScreenEntry {
        screen_id: "dashboard".into(),
        query: BTreeMap::new(),
        pagenow: None,
        hook_suffix: None,
        plugin_page: None,
        title: None,
        parent_file: None,
        submenu_file: None,
        typenow: None,
        page_hook: None,
    };
    let scope = env.enter_screen(&entry, None).unwrap();
    assert!(scope.set_screen().is_ok());
    assert_eq!(
        scope.capture_action_stopping("admin_notices", &[]).1,
        Some(Interrupted::Redirect {
            location: "x".into(),
            status: 302
        })
    );
    assert_eq!(scope.do_action("admin_head", &[]).unwrap(), "admin_head");
    assert_eq!(
        scope
            .capture_action("admin_notices", &[], &["skipped"])
            .len(),
        1
    );
    assert!(scope.exited());
    let mut ran = false;
    let assets = scope.capture_assets(&mut || ran = true);
    assert!(ran && assets.ajaxurl == "/ajax");
    assert_eq!(scope.call_page("x"), Err(Interrupted::Exited));

    let admin: &dyn ClassicAdmin = &Fake;
    assert_eq!(admin.plugin_page_hook("acme", "").as_deref(), Some("acme"));
    assert!(admin.user_can_access(&path("index.php"), Some(1)));
    assert_eq!(admin.page_title(), "T");
}

#[test]
fn registrar_is_a_shared_callback() {
    let registrar: Registrar = Rc::new(|_pages, _routes| {});
    let _ = registrar.clone();
}

#[test]
fn call_headers_are_found_by_any_spelling() {
    let call = AdminCall {
        route: RouteName::new("ss-admin-api/router").unwrap(),
        method: RestMethod::Get,
        path_params: BTreeMap::new(),
        query: BTreeMap::new(),
        body: Value::Null,
        user: None,
        headers: BTreeMap::from([("x_ss_admin_base".to_owned(), vec!["https://a/".to_owned()])]),
        raw_body: Vec::new(),
    };
    assert_eq!(call.header("X-SS-Admin-Base"), Some("https://a/"));
    assert_eq!(call.header("x_ss_admin_base"), Some("https://a/"));
    assert_eq!(call.header("x-other"), None);
}

#[test]
fn redirect_target_shape() {
    let target = RedirectTarget {
        redirect: Some("x.php".into()),
        location: None,
    };
    assert_eq!(
        target.to_value(),
        Value::map([
            ("redirect", Value::from("x.php")),
            ("location", Value::Null)
        ])
    );
}

#[test]
fn admin_context_round_trips() {
    assert_eq!(AdminContext::parse("network"), Some(AdminContext::Network));
    assert_eq!(AdminContext::parse("nope"), None);
    assert_eq!(AdminContext::default(), AdminContext::Site);
    for context in [
        AdminContext::Site,
        AdminContext::Network,
        AdminContext::User,
    ] {
        assert_eq!(AdminContext::parse(context.as_str()), Some(context));
    }
}

#[test]
fn bad_origin_is_an_invalid_origin_error() {
    assert!(matches!(
        OriginPattern::parse("*"),
        Err(AdminError::InvalidOrigin(_))
    ));
}

#[test]
fn captured_asset_keys_follow_the_reference() {
    let asset = CapturedAsset {
        handle: "h".into(),
        src: "s".into(),
        same_origin: true,
        data: "d".into(),
        before: "b".into(),
        after: "a".into(),
        translations: "t".into(),
        media: "all".into(),
    };
    let Value::Map(map) = asset.to_value() else {
        panic!("a map");
    };
    let keys: Vec<&str> = map.keys().map(String::as_str).collect();
    let want = [
        "handle",
        "src",
        "sameOrigin",
        "data",
        "before",
        "after",
        "translations",
        "media",
    ];
    assert_eq!(keys, want);
    assert_eq!(map["sameOrigin"], Value::Bool(true));
}

struct FakeWrite;
impl WriteScope for FakeWrite {
    fn run(
        &self,
        prefix: &str,
        write: &mut dyn FnMut() -> Result<Value, AdminError>,
    ) -> Result<Value, AdminError> {
        let _ = prefix;
        write()
    }
}

struct FakeBulk;
impl BulkActions for FakeBulk {
    fn run(
        &self,
        screen_id: &str,
        _query: &BTreeMap<String, String>,
        args: &[Value],
    ) -> Result<BulkOutcome, AdminError> {
        Ok(BulkOutcome {
            result: Value::from(format!("{screen_id}:{}", args.len())),
            redirect: Some("edit.php".to_string()),
        })
    }
}

struct FakeStep;
impl PrivacyStep for FakeStep {
    fn run(&self, step: &mut dyn FnMut() -> Result<Value, StepEnd>) -> Result<StepEnd, AdminError> {
        Ok(match step() {
            Ok(v) => StepEnd::Answered(v),
            Err(end) => end,
        })
    }
}

#[test]
fn write_scope_runs_the_write_through_a_trait_object() {
    let scope: &dyn WriteScope = &FakeWrite;
    let out = scope.run("users", &mut || Ok(Value::from(7))).unwrap();
    assert_eq!(out, Value::from(7));
}

#[test]
fn bulk_actions_are_object_safe() {
    let bulk: &dyn BulkActions = &FakeBulk;
    let out = bulk
        .run("edit-post", &BTreeMap::new(), &[Value::Null])
        .unwrap();
    assert_eq!(out.result, Value::from("edit-post:1"));
    assert_eq!(out.redirect.as_deref(), Some("edit.php"));
}

#[test]
fn privacy_step_is_object_safe() {
    let step: &dyn PrivacyStep = &FakeStep;
    let end = step.run(&mut || Ok(Value::from(1))).unwrap();
    assert_eq!(end, StepEnd::Answered(Value::from(1)));
    let end = step
        .run(&mut || {
            Err(StepEnd::Died {
                message: String::new(),
            })
        })
        .unwrap();
    assert_eq!(
        end,
        StepEnd::Died {
            message: String::new()
        }
    );
}

#[test]
fn outcome_and_step_end_are_clone_debug_partial_eq() {
    let o = BulkOutcome {
        result: Value::Null,
        redirect: None,
    };
    assert_eq!(o.clone(), o);
    assert!(!format!("{o:?}").is_empty());
    for e in [
        StepEnd::Answered(Value::Null),
        StepEnd::Refused {
            message: "m".into(),
            data: Value::Null,
        },
        StepEnd::Sent {
            success: true,
            data: Value::Null,
        },
        StepEnd::Died {
            message: "x".into(),
        },
    ] {
        assert_eq!(e.clone(), e);
        assert!(!format!("{e:?}").is_empty());
    }
}
