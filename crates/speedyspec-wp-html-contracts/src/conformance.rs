//! Conformance cases any implementation of the ports must pass, taken from WordPress's own HTML API tests
//! (`wpHtmlDecoder.php`, `wpHtmlDoctypeInfo.php`). An implementation's tests call [`check_decoding`] and
//! [`check_doctype`] and assert that no failure comes back.

use crate::{
    CaseSensitivity, CompatMode, DecodeContext, DoctypeInfo, DoctypeParsing, HtmlDecoding,
};

/// One `decode()` case: context, raw text, decoded text.
pub const DECODE_CASES: &[(DecodeContext, &[u8], &[u8])] = &[
    (DecodeContext::Data, b"Fish &amp; Chips", b"Fish & Chips"),
    (DecodeContext::Data, b"&amp", b"&"),
    (DecodeContext::Attribute, b"&amp", b"&"),
    (DecodeContext::Attribute, b"&notin", b"&notin"),
    (DecodeContext::Data, b"&notin", "\u{AC}in".as_bytes()),
    (DecodeContext::Attribute, b"&Aacute=", b"&Aacute="),
    (DecodeContext::Attribute, b"&copy=", b"&copy="),
    (DecodeContext::Data, b"a&#0;b", "a\u{FFFD}b".as_bytes()),
    (DecodeContext::Data, b"&#x80;", "\u{20AC}".as_bytes()),
    (DecodeContext::Data, b"&#xD800;", "\u{FFFD}".as_bytes()),
    (DecodeContext::Data, b"&#x110000;", "\u{FFFD}".as_bytes()),
    (DecodeContext::Data, b"&#;", b"&#;"),
    (DecodeContext::Data, b"&bogus;", b"&bogus;"),
    (DecodeContext::Data, b"\xff&lt;\xfe", b"\xff<\xfe"),
];

/// One `attribute_starts_with()` case: haystack, search text, case sensitivity, expected.
pub const STARTS_WITH_CASES: &[(&[u8], &[u8], CaseSensitivity, bool)] = &[
    (
        b"javascript&#58;alert(1)",
        b"javascript:",
        CaseSensitivity::CaseSensitive,
        true,
    ),
    (
        b"JaVaScRiPt:alert(1)",
        b"javascript:",
        CaseSensitivity::AsciiCaseInsensitive,
        true,
    ),
    (
        b"JaVaScRiPt:alert(1)",
        b"javascript:",
        CaseSensitivity::CaseSensitive,
        false,
    ),
    (
        b"&#x6A;avascript&colon;",
        b"javascript:",
        CaseSensitivity::CaseSensitive,
        true,
    ),
    (
        b"java",
        b"javascript",
        CaseSensitivity::CaseSensitive,
        false,
    ),
    (b"&amp;", b"&&", CaseSensitivity::CaseSensitive, false),
    (b"&fjlig;ord", b"f", CaseSensitivity::CaseSensitive, true),
    (b"", b"http", CaseSensitivity::CaseSensitive, false),
];

/// One `from_doctype_token()` case: the token, then the name, public and system identifiers and mode it indicates;
/// `None` for the mode when the text is not a DOCTYPE token.
#[allow(clippy::type_complexity)]
pub const DOCTYPE_CASES: &[(&[u8], Option<(Option<&[u8]>, Option<&[u8]>, Option<&[u8]>, CompatMode)>)] = &[
    (b"<!DOCTYPE>", Some((None, None, None, CompatMode::Quirks))),
    (b"<!DOCTYPE html>", Some((Some(b"html"), None, None, CompatMode::NoQuirks))),
    (b"<!DOCTYPEhtml>", Some((Some(b"html"), None, None, CompatMode::NoQuirks))),
    (b"<!DOCTYPE UPPERCASE>", Some((Some(b"uppercase"), None, None, CompatMode::Quirks))),
    (
        b"<!DOCTYPE html PUBLIC \"-//W3C//DTD HTML 4.01//EN\" \"http://www.w3.org/TR/html4/strict.dtd\">",
        Some((
            Some(b"html"),
            Some(b"-//W3C//DTD HTML 4.01//EN"),
            Some(b"http://www.w3.org/TR/html4/strict.dtd"),
            CompatMode::NoQuirks,
        )),
    ),
    (b"<!DOCTYPE html PUBLIC>", Some((Some(b"html"), None, None, CompatMode::Quirks))),
    (b"<!DOCTYPE html SYSTEM 'xyz>", Some((Some(b"html"), None, Some(b"xyz"), CompatMode::Quirks))),
    (
        b"<!DOCTYPE html PUBLIC \"-//W3C//DTD HTML 4.01 Frameset//\" \"non-empty\">",
        Some((
            Some(b"html"),
            Some(b"-//W3C//DTD HTML 4.01 Frameset//"),
            Some(b"non-empty"),
            CompatMode::LimitedQuirks,
        )),
    ),
    (
        b"<!DOCTYPE html PUBLIC \"-//W3C//DTD HTML 4.01 Frameset//\">",
        Some((Some(b"html"), Some(b"-//W3C//DTD HTML 4.01 Frameset//"), None, CompatMode::Quirks)),
    ),
    (b"<!DOCTYPE null-\0 PUBLIC '\0' '\0\0'>", Some((
        Some("null-\u{FFFD}".as_bytes()),
        Some("\u{FFFD}".as_bytes()),
        Some("\u{FFFD}\u{FFFD}".as_bytes()),
        CompatMode::Quirks,
    ))),
    (b"", None),
    (b"<html>", None),
    (b"<!-- comment -->", None),
    (b"<!DOCTYPE html> ", None),
];

/// The decoding cases `decoder` gets wrong, described; empty when it passes.
pub fn check_decoding(decoder: &impl HtmlDecoding) -> Vec<String> {
    let mut failures = Vec::new();
    for (context, raw, want) in DECODE_CASES {
        let got = decoder.decode(*context, raw);
        if &*got != *want {
            failures.push(format!(
                "decode({context:?}, {:?}) = {:?}",
                lossy(raw),
                lossy(&got)
            ));
        }
    }
    for (haystack, search, sensitivity, want) in STARTS_WITH_CASES {
        if decoder.attribute_starts_with(haystack, search, *sensitivity) != *want {
            failures.push(format!(
                "attribute_starts_with({:?}, {:?}, {sensitivity:?}) != {want}",
                lossy(haystack),
                lossy(search)
            ));
        }
    }
    if decoder.code_point_to_utf8_bytes(0x1F600) != "\u{1F600}".as_bytes()
        || decoder.code_point_to_utf8_bytes(0xD800) != "\u{FFFD}".as_bytes()
    {
        failures.push("code_point_to_utf8_bytes".to_owned());
    }
    if decoder.read_character_reference(DecodeContext::Data, b"a&lt;b", 1)
        != Some((b"<".to_vec(), 4))
    {
        failures.push("read_character_reference(data, \"a&lt;b\", 1)".to_owned());
    }
    failures
}

/// The DOCTYPE cases `parser` gets wrong, described; empty when it passes.
pub fn check_doctype(parser: &impl DoctypeParsing) -> Vec<String> {
    let mut failures = Vec::new();
    for (token, want) in DOCTYPE_CASES {
        let want = want.map(|(name, public, system, mode)| DoctypeInfo {
            name: name.map(<[u8]>::to_vec),
            public_identifier: public.map(<[u8]>::to_vec),
            system_identifier: system.map(<[u8]>::to_vec),
            indicated_compatibility_mode: mode,
        });
        let got = parser.from_doctype_token(token);
        if got != want {
            failures.push(format!(
                "from_doctype_token({:?}) = {got:?}, want {want:?}",
                lossy(token)
            ));
        }
    }
    failures
}

fn lossy(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}
