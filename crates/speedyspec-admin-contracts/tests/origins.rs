//! Admin origins: patterns parse and match, and the admin base header is taken only from an allowed origin.

use speedyspec_admin_contracts::{AdminBase, AdminError, AdminOrigins, OriginPattern};

#[test]
fn bare_star_is_refused() {
    assert!(matches!(
        OriginPattern::parse("*"),
        Err(AdminError::InvalidOrigin(_))
    ));
    for bad in [
        "https://*",
        "https://a.example/path",
        "admin.example",
        "https://a*.example",
        "https://*.*.example",
        "ftp://a.example",
        "https://a.example:x",
        "",
    ] {
        assert!(OriginPattern::parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn subdomain_pattern_matches_one_label() {
    let p = OriginPattern::parse("https://admin.*.example").unwrap();
    assert!(p.matches("https://admin.a.example"));
    assert!(p.matches("HTTPS://Admin.A.Example"));
    assert!(!p.matches("https://admin.a.b.example"));
    assert!(!p.matches("http://admin.a.example"));
    assert!(!p.matches("https://admin..example"));
    assert!(!p.matches("https://admin.example"));
    let first = OriginPattern::parse("https://*.example").unwrap();
    assert!(first.matches("https://a.example"));
    assert!(!first.matches("https://a.b.example"));
    assert!(!first.matches("https://example"));
}

#[test]
fn exact_pattern_matches_only_itself() {
    let p = OriginPattern::parse("https://a.example").unwrap();
    assert!(p.matches("https://a.example"));
    assert!(p.matches("https://A.EXAMPLE"));
    assert!(p.matches("https://a.example:443"));
    assert!(!p.matches("https://a.example:8443"));
    assert!(!p.matches("http://a.example"));
    assert!(!p.matches("https://b.a.example"));
    assert!(!p.matches("https://a.example/"));
    let explicit = OriginPattern::parse("https://a.example:443").unwrap();
    assert!(explicit.matches("https://a.example"));
    let port = OriginPattern::parse("http://localhost:8080").unwrap();
    assert!(port.matches("http://localhost:8080"));
    assert!(!port.matches("http://localhost"));
}

#[test]
fn origin_lists_parse() {
    let list =
        AdminOrigins::parse_list("https://a.example, https://*.b.example\nhttp://localhost:3000")
            .unwrap();
    assert!(list.allows("https://a.example"));
    assert!(list.allows("https://x.b.example"));
    assert!(list.allows("http://localhost:3000"));
    assert!(!list.allows("https://c.example"));
    assert!(AdminOrigins::parse_list("https://a.example, *").is_err());
    assert!(
        !AdminOrigins::parse_list("")
            .unwrap()
            .allows("https://a.example")
    );
}

#[test]
fn admin_base_comes_from_an_allowed_origin() {
    let allow = AdminOrigins::parse_list("https://admin.*.example").unwrap();
    let url = "https://admin.my-site.example/sites/my-blog/";
    let base = AdminBase::from_header(url, &allow).unwrap();
    assert_eq!(base.url, url);
    assert_eq!(base.origin(), "https://admin.my-site.example");
    assert_eq!(
        AdminBase::from_header("https://admin.my-site.example/sites/my-blog", &allow)
            .unwrap()
            .url,
        url
    );
    assert_eq!(
        AdminBase::from_header("https://admin.my-site.example", &allow)
            .unwrap()
            .url,
        "https://admin.my-site.example/"
    );
    for bad in [
        "https://u:p@admin.my-site.example/",
        "https://admin.my-site.example/?x",
        "https://admin.my-site.example/#y",
        "javascript:alert(1)",
        "/relative/",
        "https://evil.example/",
        "https://admin.my-site.example/a b/",
        "https://admin.my-site.example\\@evil.example/",
        "",
    ] {
        assert!(AdminBase::from_header(bad, &allow).is_none(), "{bad}");
    }
}
