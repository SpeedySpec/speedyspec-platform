//! The ports.

use std::borrow::Cow;

use crate::{CaseSensitivity, DecodeContext, DoctypeInfo};

/// `WP_HTML_Decoder`'s surface. Each method answers as WordPress's static method of the same name.
pub trait HtmlDecoding {
    /// `decode( $context, $text )`: every character reference replaced. Borrows when nothing changed.
    fn decode<'a>(&self, context: DecodeContext, text: &'a [u8]) -> Cow<'a, [u8]>;

    /// `decode_text_node( $text )`.
    fn decode_text_node<'a>(&self, text: &'a [u8]) -> Cow<'a, [u8]> {
        self.decode(DecodeContext::Data, text)
    }

    /// `decode_attribute( $text )`.
    fn decode_attribute<'a>(&self, text: &'a [u8]) -> Cow<'a, [u8]> {
        self.decode(DecodeContext::Attribute, text)
    }

    /// `read_character_reference( $context, $text, $at, &$match_byte_length )`: the decoded reference at `at` and
    /// the bytes it spans, or `None` (WordPress's `null`) when no reference starts there.
    fn read_character_reference(
        &self,
        context: DecodeContext,
        text: &[u8],
        at: usize,
    ) -> Option<(Vec<u8>, usize)>;

    /// `code_point_to_utf8_bytes( $code_point )`: the UTF-8 bytes, or U+FFFD where there is no such character.
    fn code_point_to_utf8_bytes(&self, code_point: u32) -> Vec<u8>;

    /// `attribute_starts_with( $haystack, $search_text, $case_sensitivity )`.
    fn attribute_starts_with(
        &self,
        haystack: &[u8],
        search_text: &[u8],
        case_sensitivity: CaseSensitivity,
    ) -> bool;
}

/// `WP_HTML_Doctype_Info::from_doctype_token()`.
pub trait DoctypeParsing {
    /// What the DOCTYPE token `doctype_html` (the whole `<!DOCTYPE …>` text) says; `None` when it is not a DOCTYPE
    /// token.
    // WordPress's name for it: the static `WP_HTML_Doctype_Info::from_doctype_token()`.
    #[allow(clippy::wrong_self_convention)]
    fn from_doctype_token(&self, doctype_html: &[u8]) -> Option<DoctypeInfo>;
}

/// What the processors report about their callers' mistakes. The PHP binding adapts it to WordPress's
/// `_doing_it_wrong()` and `wp_trigger_error()`, which run their hooks; a Rust caller may log or ignore.
pub trait HtmlNotices {
    /// `_doing_it_wrong( $function_name, $message, $version )`. The message is already translated.
    fn doing_it_wrong(&self, function_name: &str, message: &str, version: &str);

    /// `wp_trigger_error( $function_name, $message, $error_level )`. `error_level` is PHP's `E_USER_*` value.
    fn trigger_error(&self, function_name: &str, message: &str, error_level: i64);
}
