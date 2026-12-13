#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! Contracts for WordPress's HTML API (`wp-includes/html-api/`).
//!
//! The values the HTML API hands around, as plain Rust values that know nothing about PHP:
//!
//! - [`Span`] is `WP_HTML_Span`, [`TextReplacement`] is `WP_HTML_Text_Replacement`, [`AttributeToken`] is
//!   `WP_HTML_Attribute_Token`, [`Token`] is `WP_HTML_Token`, [`StackEvent`] is `WP_HTML_Stack_Event` and
//!   [`DoctypeInfo`] is `WP_HTML_Doctype_Info`.
//!
//! And the ports an implementation is built from or fills:
//!
//! - [`HtmlDecoding`] is `WP_HTML_Decoder`'s surface;
//! - [`DoctypeParsing`] is `WP_HTML_Doctype_Info::from_doctype_token()`;
//! - [`HtmlNotices`] is what the processors report through `_doing_it_wrong()` and `wp_trigger_error()`, a driven
//!   port the PHP binding adapts to WordPress's functions.
//!
//! [`conformance`] holds cases from WordPress's own tests that any implementation must pass.
//!
//! Text is bytes throughout. PHP strings are bytes, every offset in the HTML API is a byte offset, and the input may
//! be invalid UTF-8.

pub mod conformance;
mod doctype;
mod ports;
mod values;

pub use doctype::{CompatMode, DoctypeInfo};
pub use ports::{DoctypeParsing, HtmlDecoding, HtmlNotices};
pub use speedyspec_wp_html_syntax::{CaseSensitivity, DecodeContext};
pub use values::{
    AttributeToken, Namespace, Span, StackEvent, StackOperation, TextReplacement, Token,
};
