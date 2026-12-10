//! The ports are object-safe, their values are plain values, their keys are the container names and their errors
//! describe themselves.

use speedyspec_wp_dashboard_contracts::{
    BrowserCheck, CapturedBox, ClassicCall, CommunityEvents, DashboardError, DashboardMemento,
    DashboardSetup, EventsError, FeedError, FeedItem, FeedItems, Feeds, HappyChecks, LayoutColumns,
    MetaBoxContext, MetaBoxEntry, MetaBoxLayout, PhpCheck, PhpUpdateUrls, ScreenBoxOption,
    ScreenBoxes, keys,
};

fn _object_safe_setup(_: &dyn DashboardSetup) {}
fn _object_safe_memento(_: &dyn DashboardMemento) {}
fn _object_safe_events(_: &dyn CommunityEvents) {}
fn _object_safe_feeds(_: &dyn Feeds) {}
fn _object_safe_checks(_: &dyn HappyChecks) {}

fn plain<T: Clone + std::fmt::Debug + PartialEq>(value: T) {
    assert_eq!(value.clone(), value);
}

fn error<T: Clone + std::fmt::Debug + PartialEq + std::error::Error>(value: T, text: &str) {
    plain(value.clone());
    assert_eq!(value.to_string(), text);
}

#[test]
fn the_keys_are_the_container_names() {
    assert_eq!(
        keys::DASHBOARD_SETUP,
        "SpeedySpec\\WpDashboard\\DashboardSetup"
    );
    assert_eq!(
        keys::COMMUNITY_EVENTS,
        "SpeedySpec\\WpDashboard\\CommunityEvents"
    );
    assert_eq!(keys::FEEDS, "SpeedySpec\\WpDashboard\\Feeds");
    assert_eq!(keys::HAPPY_CHECKS, "SpeedySpec\\WpDashboard\\HappyChecks");
}

#[test]
fn the_errors_describe_themselves() {
    error(
        DashboardError::Failed {
            label: "wp_dashboard_setup".to_owned(),
            detail: "boom".to_owned(),
        },
        "wp_dashboard_setup failed: boom",
    );
    error(
        EventsError::Failed {
            code: "api-error".to_owned(),
            message: "down".to_owned(),
        },
        "api-error: down",
    );
    error(
        FeedError::Failed {
            message: "no feed".to_owned(),
        },
        "no feed",
    );
}

#[test]
fn the_values_are_plain_values() {
    plain(MetaBoxEntry {
        id: "dashboard_right_now".to_owned(),
        callback: Some("wp_dashboard_right_now".to_owned()),
    });
    plain(MetaBoxContext {
        context: "normal".to_owned(),
        entries: Vec::new(),
    });
    plain(CapturedBox {
        id: "x".to_owned(),
        html: String::new(),
        error: false,
        configurable: true,
    });
    plain(MetaBoxLayout {
        contexts: vec![("normal".to_owned(), vec!["x".to_owned()])],
        boxes: Vec::new(),
    });
    plain(LayoutColumns { max: 4, default: 2 });
    plain(ScreenBoxOption {
        id: "x".to_owned(),
        title: "X".to_owned(),
        hidden: false,
    });
    plain(ScreenBoxes {
        registered: true,
        any: false,
        options: Vec::new(),
    });
    plain(ClassicCall::RecentCommentRow { comment_id: 4 });
    plain(ClassicCall::BrowserNag);
    plain(FeedItem {
        title: "t".to_owned(),
        link: "l".to_owned(),
    });
    plain(FeedItems {
        quantity: 0,
        items: Vec::new(),
    });
    plain(BrowserCheck {
        is_ie: false,
        insecure: false,
        name: "Firefox".to_owned(),
        update_url: String::new(),
        img_src: String::new(),
        img_src_ssl: String::new(),
    });
    plain(PhpCheck {
        is_secure: None,
        is_lower_than_future_minimum: false,
        recommended_version: "8.3".to_owned(),
    });
    plain(PhpUpdateUrls {
        update_url: String::new(),
        annotation: String::new(),
        default_url: String::new(),
        direct_url: String::new(),
        php_version: String::new(),
    });
}

#[test]
fn the_tree_has_no_php() {
    let manifest = include_str!("../Cargo.toml");
    assert!(!manifest.contains("speedyspec-php"));
    assert!(!manifest.contains("ext-php-rs"));
}
