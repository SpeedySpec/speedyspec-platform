#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! SpeedySpec's PHP APIs are native: Rust functions the embedded PHP engine declares. IDEs cannot see them, so each
//! area describes its PHP surface as [`StubFunction`]s, renders them into one checked-in stub file with [`render`],
//! keeps the file current with [`check_or_update`], and proves the description matches what the runtime declares
//! with [`missing`].

use std::path::Path;

/// The environment variable that lets [`check_or_update`] rewrite a stub file.
pub const UPDATE_ENV: &str = "SPEEDYSPEC_UPDATE_STUBS";

/// One parameter of a stubbed function.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StubParam {
    /// Without the `$`.
    pub name: String,
    /// A PHP type declaration (`string`, `callable|string`, `?int`); `None` for untyped.
    pub ty: Option<String>,
    /// The default as PHP source (`''`, `null`, `10`, `array()`); `None` when required.
    pub default: Option<String>,
    pub by_ref: bool,
}

/// One stubbed global function.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StubFunction {
    pub name: String,
    pub params: Vec<StubParam>,
    /// A PHP return type declaration; `None` for none.
    pub returns: Option<String>,
    /// The docblock text, one line per line.
    pub doc: String,
}

fn render_param(param: &StubParam) -> String {
    let mut out = String::new();
    if let Some(ty) = &param.ty {
        out.push_str(ty);
        out.push(' ');
    }
    if param.by_ref {
        out.push('&');
    }
    out.push('$');
    out.push_str(&param.name);
    if let Some(default) = &param.default {
        out.push_str(" = ");
        out.push_str(default);
    }
    out
}

fn docblock(text: &str) -> String {
    let mut out = String::from("/**\n");
    for line in text.lines() {
        if line.is_empty() {
            out.push_str(" *\n");
        } else {
            out.push_str(" * ");
            out.push_str(line);
            out.push('\n');
        }
    }
    out.push_str(" */\n");
    out
}

/// A stub file: `header` as the file's docblock, then each function with its docblock and an empty body.
pub fn render(header: &str, functions: &[StubFunction]) -> String {
    let mut out = String::from("<?php\n");
    out.push_str(&docblock(&format!(
        "{header}\n\nPHPStorm stubs: declarations only, implemented natively by SpeedySpec. Never loaded."
    )));
    for function in functions {
        out.push('\n');
        out.push_str(&docblock(&function.doc));
        let params: Vec<String> = function.params.iter().map(render_param).collect();
        out.push_str(&format!(
            "function {}({})",
            function.name,
            params.join(", ")
        ));
        if let Some(returns) = &function.returns {
            out.push_str(": ");
            out.push_str(returns);
        }
        out.push_str(" {}\n");
    }
    out
}

/// The `declared` function names with no stub, compared as PHP does (case-insensitively), sorted.
pub fn missing(declared: &[String], stubs: &[StubFunction]) -> Vec<String> {
    let stubbed: std::collections::BTreeSet<String> =
        stubs.iter().map(|s| s.name.to_ascii_lowercase()).collect();
    let mut out: Vec<String> = declared
        .iter()
        .map(|name| name.to_ascii_lowercase())
        .filter(|name| !stubbed.contains(name))
        .collect();
    out.sort();
    out.dedup();
    out
}

/// Checks that the file at `path` holds `rendered`. With [`UPDATE_ENV`] set to `1`, writes it instead.
pub fn check_or_update(path: &Path, rendered: &str) -> Result<(), String> {
    let current = std::fs::read_to_string(path).unwrap_or_default();
    if current == rendered {
        return Ok(());
    }
    if std::env::var(UPDATE_ENV).as_deref() == Ok("1") {
        return std::fs::write(path, rendered).map_err(|err| format!("{}: {err}", path.display()));
    }
    let changed = rendered
        .lines()
        .zip(current.lines())
        .position(|(a, b)| a != b);
    Err(format!(
        "{} is out of date (first difference at line {}); run with {UPDATE_ENV}=1 to rewrite it",
        path.display(),
        changed.map_or_else(
            || rendered.lines().count().min(current.lines().count()) + 1,
            |i| i + 1
        )
    ))
}
