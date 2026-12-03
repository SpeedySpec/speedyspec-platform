//! The dependency ports are object-safe, the value is a plain value and the keys are the container's names.

use std::collections::BTreeMap;

use speedyspec_wp_scripts_contracts::{
    Dependencies, Dependency, DependencyKind, ScriptModules, keys,
};

fn dependency(handle: &str, deps: &[&str]) -> Dependency {
    Dependency {
        handle: handle.to_owned(),
        src: format!("/{handle}.js"),
        deps: deps.iter().map(|d| (*d).to_owned()).collect(),
        ver: Some("1.0".to_owned()),
        media: "all".to_owned(),
        data: String::new(),
        before: vec!["a".to_owned()],
        after: vec!["b".to_owned()],
        translations_path: String::new(),
        conditional: String::new(),
        rtl_src: (handle == "lib").then(|| "/lib-rtl.css".to_owned()),
        rtl_replace: false,
    }
}

struct Fake;

impl Dependencies for Fake {
    fn kind(&self) -> DependencyKind {
        DependencyKind::Scripts
    }
    fn queue(&self) -> Vec<String> {
        vec!["app".to_owned()]
    }
    fn registered(&self, handle: &str) -> Option<Dependency> {
        match handle {
            "app" => Some(dependency("app", &["lib"])),
            "lib" => Some(dependency("lib", &[])),
            _ => None,
        }
    }
    fn load_order(&self, handles: &[String]) -> Vec<String> {
        let mut order = Vec::new();
        for handle in handles {
            if let Some(found) = self.registered(handle) {
                order.extend(found.deps);
                order.push(found.handle);
            }
        }
        order
    }
    fn base_url(&self) -> String {
        "https://example.test".to_owned()
    }
    fn content_url(&self) -> String {
        "https://example.test/wp-content".to_owned()
    }
    fn translations(&self, handle: &str) -> Option<String> {
        (handle == "app").then(|| "{}".to_owned())
    }
}

struct FakeModules;

impl ScriptModules for FakeModules {
    fn urls(&self, ids: &[String]) -> BTreeMap<String, String> {
        ids.iter()
            .map(|id| (id.clone(), format!("/{id}.mjs")))
            .collect()
    }
}

#[test]
fn dependencies_are_object_safe_and_load_dependencies_first() {
    let deps: Box<dyn Dependencies> = Box::new(Fake);
    assert_eq!(deps.kind(), DependencyKind::Scripts);
    assert_eq!(deps.queue(), ["app"]);
    assert_eq!(deps.load_order(&deps.queue()), ["lib", "app"]);
    assert!(deps.registered("missing").is_none());
    assert_eq!(deps.translations("app").as_deref(), Some("{}"));
    assert_eq!(deps.base_url(), "https://example.test");
    assert_eq!(deps.content_url(), "https://example.test/wp-content");
    let lib = deps.registered("lib").unwrap();
    assert_eq!(lib.rtl_src.as_deref(), Some("/lib-rtl.css"));
    assert!(!lib.rtl_replace && lib.conditional.is_empty());
}

#[test]
fn script_modules_are_object_safe() {
    let modules: Box<dyn ScriptModules> = Box::new(FakeModules);
    let urls = modules.urls(&["m".to_owned()]);
    assert_eq!(urls.get("m").map(String::as_str), Some("/m.mjs"));
}

#[test]
fn values_are_clone_debug_and_equal() {
    let d = dependency("app", &["lib"]);
    assert_eq!(d.clone(), d);
    assert!(format!("{d:?}").contains("app"));
    assert_ne!(DependencyKind::Scripts, DependencyKind::Styles);
    assert_eq!(DependencyKind::Styles.clone(), DependencyKind::Styles);
    assert!(format!("{:?}", DependencyKind::Styles).contains("Styles"));
}

#[test]
fn the_keys_are_the_container_names() {
    assert_eq!(keys::SCRIPTS, "SpeedySpec\\WpScripts\\Scripts");
    assert_eq!(keys::STYLES, "SpeedySpec\\WpScripts\\Styles");
    assert_eq!(keys::SCRIPT_MODULES, "SpeedySpec\\WpScripts\\ScriptModules");
}
