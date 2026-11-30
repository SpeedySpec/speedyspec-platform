//! Stubs render as PHPStorm reads them, missing declarations are found, and the checked-in file is kept in step.

use speedyspec_php_stubs::{StubFunction, StubParam, check_or_update, missing, render};

fn param(name: &str, ty: &str, default: Option<&str>) -> StubParam {
    StubParam {
        name: name.into(),
        ty: Some(ty.into()),
        default: default.map(Into::into),
        by_ref: false,
    }
}

fn add_menu_page() -> StubFunction {
    StubFunction {
        name: "add_menu_page".into(),
        params: vec![
            param("page_title", "string", None),
            param("menu_title", "string", None),
            param("capability", "string", None),
            param("menu_slug", "string", None),
            param("callback", "callable|string", Some("''")),
            param("icon_url", "string", Some("''")),
            param("position", "int|float|null", Some("null")),
        ],
        returns: Some("string".into()),
        doc: "Adds a top-level menu page.".into(),
    }
}

#[test]
fn renders_function() {
    let want = "<?php\n/**\n * SpeedySpec admin API\n *\n * PHPStorm stubs: declarations only, implemented natively by SpeedySpec. Never loaded.\n */\n\n/**\n * Adds a top-level menu page.\n */\nfunction add_menu_page(string $page_title, string $menu_title, string $capability, string $menu_slug, callable|string $callback = '', string $icon_url = '', int|float|null $position = null): string {}\n";
    assert_eq!(render("SpeedySpec admin API", &[add_menu_page()]), want);
}

#[test]
fn renders_untyped_and_by_reference() {
    let f = StubFunction {
        name: "x".into(),
        params: vec![StubParam {
            name: "a".into(),
            ty: None,
            default: None,
            by_ref: true,
        }],
        returns: None,
        doc: "One.\nTwo.".into(),
    };
    assert!(render("H", &[f]).ends_with("/**\n * One.\n * Two.\n */\nfunction x(&$a) {}\n"));
}

#[test]
fn missing_is_case_insensitive() {
    let declared = vec!["Add_Menu_Page".to_string(), "remove_menu_page".to_string()];
    assert_eq!(
        missing(&declared, &[add_menu_page()]),
        vec!["remove_menu_page".to_string()]
    );
}

#[test]
fn check_or_update_detects_drift() {
    let dir = std::env::temp_dir().join(format!("speedyspec-php-stubs-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("stubs.php");
    std::fs::write(&path, "a").unwrap();
    // SAFETY: tests in this binary that touch the variable run in this one test only.
    unsafe { std::env::remove_var("SPEEDYSPEC_UPDATE_STUBS") };
    assert!(check_or_update(&path, "b").is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "a");
    unsafe { std::env::set_var("SPEEDYSPEC_UPDATE_STUBS", "1") };
    assert!(check_or_update(&path, "b").is_ok());
    unsafe { std::env::remove_var("SPEEDYSPEC_UPDATE_STUBS") };
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "b");
    assert!(check_or_update(&path, "b").is_ok());
    std::fs::remove_dir_all(&dir).unwrap();
}
