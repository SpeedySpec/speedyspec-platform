//! `attribute_starts_with` against WordPress's own `WP_HTML_Decoder::attribute_starts_with()`, recorded over the data
//! providers of WordPress's `wpHtmlDecoder.php` (`data/attribute-starts-with.json`, by
//! `data/record-attribute-starts-with.php`), each case both case-sensitive and ASCII-case-insensitive.

use std::path::Path;

use serde_json::Value;
use speedyspec_wp_html_syntax::{CaseSensitivity, attribute_starts_with};

fn hex(value: &Value) -> Vec<u8> {
    let text = value.as_str().expect("a hex string");
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).expect("hex"))
        .collect()
}

#[test]
fn matches_wordpress() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/attribute-starts-with.json");
    let recorded: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let cases = recorded["cases"].as_array().unwrap();
    assert!(cases.len() >= 78, "the recording lost cases");
    let mut failures = Vec::new();
    for case in cases {
        let (haystack, search) = (hex(&case["haystack"]), hex(&case["search"]));
        let sensitivity = if case["insensitive"].as_bool().unwrap() {
            CaseSensitivity::AsciiCaseInsensitive
        } else {
            CaseSensitivity::CaseSensitive
        };
        let got = attribute_starts_with(&haystack, &search, sensitivity);
        if got != case["expected"].as_bool().unwrap() {
            failures.push(format!(
                "{:?} starts with {:?} ({sensitivity:?}): got {got}",
                String::from_utf8_lossy(&haystack),
                String::from_utf8_lossy(&search)
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn reference_longer_than_the_rest_of_the_search_is_a_prefix() {
    assert!(attribute_starts_with(
        b"&fjlig;ord",
        b"f",
        CaseSensitivity::CaseSensitive
    ));
    assert!(attribute_starts_with(
        b"&fjlig;ord",
        b"fjord",
        CaseSensitivity::CaseSensitive
    ));
    assert!(!attribute_starts_with(
        b"&fjlig;ord",
        b"fr",
        CaseSensitivity::CaseSensitive
    ));
}

#[test]
fn an_ampersand_that_starts_no_reference_is_itself() {
    assert!(attribute_starts_with(
        b"&bogus",
        b"&b",
        CaseSensitivity::CaseSensitive
    ));
    assert!(!attribute_starts_with(
        b"",
        b"a",
        CaseSensitivity::CaseSensitive
    ));
    assert!(attribute_starts_with(
        b"anything",
        b"",
        CaseSensitivity::CaseSensitive
    ));
}
