# speedyspec-wp-html-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-wp-html-contracts.svg)](https://crates.io/crates/speedyspec-wp-html-contracts)
[![docs.rs](https://docs.rs/speedyspec-wp-html-contracts/badge.svg)](https://docs.rs/speedyspec-wp-html-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

Contracts for WordPress's HTML API: spans, text replacements, attribute tokens, tokens, stack events, DOCTYPE info, and the decoding, DOCTYPE and notice ports.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** [`html`](https://github.com/SpeedySpec/speedyspec-guide/tree/main/seams/html).

## What it gives you

- `Span`, `TextReplacement`, `AttributeToken`, `Token`, `StackEvent` and `DoctypeInfo`: WordPress's value classes as plain values.
- `HtmlDecoding` (`WP_HTML_Decoder`), `DoctypeParsing` (`WP_HTML_Doctype_Info::from_doctype_token()`) and `HtmlNotices`.
- `conformance`: cases from WordPress's own tests that any implementation must pass.

## Install

```sh
cargo add speedyspec-wp-html-contracts
```

## Requirements

Rust 1.99.

## Example

A DOCTYPE parser is a port; this one knows only the HTML5 DOCTYPE.

```rust
use speedyspec_wp_html_contracts::{CompatMode, DoctypeInfo, DoctypeParsing};

struct Html5Only;

impl DoctypeParsing for Html5Only {
    fn from_doctype_token(&self, doctype_html: &[u8]) -> Option<DoctypeInfo> {
        (doctype_html == b"<!DOCTYPE html>").then(|| DoctypeInfo {
            name: Some(b"html".to_vec()),
            public_identifier: None,
            system_identifier: None,
            indicated_compatibility_mode: CompatMode::NoQuirks,
        })
    }
}

let info = Html5Only.from_doctype_token(b"<!DOCTYPE html>").unwrap();
assert_eq!(info.indicated_compatibility_mode.as_str(), "no-quirks");
```

## Where it fits

`speedyspec-wp-html` in speedyspec-server implements these, over `speedyspec-wp-html-syntax`. See the guide's html seam.

**Ports:** `DoctypeParsing`, `HtmlDecoding`, `HtmlNotices`.

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99. SpeedySpec's own version (ADR-028) is the PHP
runtime's major, not this crate's.

## License

MIT
