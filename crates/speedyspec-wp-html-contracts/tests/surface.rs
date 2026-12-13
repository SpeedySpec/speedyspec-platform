//! The values say what WordPress says, and a trivial implementation of the ports runs the conformance checks.

use std::borrow::Cow;

use speedyspec_wp_html_contracts::conformance::{DECODE_CASES, DOCTYPE_CASES, check_decoding};
use speedyspec_wp_html_contracts::{
    CaseSensitivity, CompatMode, DecodeContext, HtmlDecoding, Namespace, Span, StackOperation,
    TextReplacement,
};

#[test]
fn names_are_wordpress_names() {
    assert_eq!(CompatMode::LimitedQuirks.as_str(), "limited-quirks");
    assert_eq!(StackOperation::Push.as_str(), "push");
    assert_eq!(StackOperation::Pop.as_str(), "pop");
    for ns in [Namespace::Html, Namespace::Svg, Namespace::Math] {
        assert_eq!(Namespace::from_name(ns.as_str().as_bytes()), Some(ns));
    }
    assert_eq!(Namespace::from_name(b"xlink"), None);
}

#[test]
fn values_construct() {
    assert_eq!(
        Span::new(3, 4),
        Span {
            start: 3,
            length: 4
        }
    );
    assert_eq!(TextReplacement::new(1, 2, "x").text, b"x");
}

/// Decodes nothing: every case that changes text fails, so the checker reports them.
struct Identity;

impl HtmlDecoding for Identity {
    fn decode<'a>(&self, _context: DecodeContext, text: &'a [u8]) -> Cow<'a, [u8]> {
        Cow::Borrowed(text)
    }
    fn read_character_reference(
        &self,
        _context: DecodeContext,
        _text: &[u8],
        _at: usize,
    ) -> Option<(Vec<u8>, usize)> {
        None
    }
    fn code_point_to_utf8_bytes(&self, _code_point: u32) -> Vec<u8> {
        Vec::new()
    }
    fn attribute_starts_with(
        &self,
        haystack: &[u8],
        search_text: &[u8],
        _case: CaseSensitivity,
    ) -> bool {
        haystack.starts_with(search_text)
    }
}

#[test]
fn the_checker_reports_failures() {
    let failures = check_decoding(&Identity);
    let changing = DECODE_CASES
        .iter()
        .filter(|(_, raw, want)| raw != want)
        .count();
    assert!(failures.len() > changing, "{failures:#?}");
    assert!(DOCTYPE_CASES.len() >= 14);
}
