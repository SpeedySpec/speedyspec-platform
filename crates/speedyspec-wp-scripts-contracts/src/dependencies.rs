//! The dependency registry ports and their plain value.

use std::collections::BTreeMap;

/// One registered script or style (a `_WP_Dependency`, with its extra data).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dependency {
    /// The handle it is registered under.
    pub handle: String,
    /// Its source URL or path.
    pub src: String,
    /// The handles it depends on.
    pub deps: Vec<String>,
    /// Its version, if it has one.
    pub ver: Option<String>,
    /// A style's media; empty for a script.
    pub media: String,
    /// The inline data attached with `wp_localize_script()`.
    pub data: String,
    /// Inline code printed before it.
    pub before: Vec<String>,
    /// Inline code printed after it.
    pub after: Vec<String>,
    /// The directory its translation files are read from.
    pub translations_path: String,
    /// A style's conditional comment (`extra['conditional']`, such as `lt IE 9`); empty for none. A style with one is
    /// not printed (`WP_Styles::do_item()`).
    pub conditional: String,
    /// A style's right-to-left stylesheet, as `WP_Styles::do_item()` resolves it when the text direction is
    /// right-to-left and the style has `rtl` data; `None` otherwise (and for a script).
    pub rtl_src: Option<String>,
    /// Whether [`rtl_src`](Self::rtl_src) replaces the stylesheet (`rtl` data `'replace'`) rather than following it.
    pub rtl_replace: bool,
}

/// Which registry a [`Dependencies`] reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DependencyKind {
    /// `wp_scripts()`.
    Scripts,
    /// `wp_styles()`.
    Styles,
}

/// A `WP_Dependencies` registry: what is registered, what is queued and in which order it loads.
pub trait Dependencies {
    /// Which registry this is.
    fn kind(&self) -> DependencyKind;

    /// The handles queued with `wp_enqueue_script()` or `wp_enqueue_style()`.
    fn queue(&self) -> Vec<String>;

    /// The registration for `handle`, if there is one.
    fn registered(&self, handle: &str) -> Option<Dependency>;

    /// `WP_Dependencies::all_deps()` order for `handles`: dependencies first.
    fn load_order(&self, handles: &[String]) -> Vec<String>;

    /// The registry's `base_url`.
    fn base_url(&self) -> String;

    /// The registry's `content_url`.
    fn content_url(&self) -> String;

    /// The JSON `print_translations()` prints for `handle`; only scripts have it.
    fn translations(&self, handle: &str) -> Option<String>;
}

/// The script module registry (`wp_script_modules()`).
pub trait ScriptModules {
    /// The URL of each module in `ids`, keyed by id; unknown ids are left out.
    fn urls(&self, ids: &[String]) -> BTreeMap<String, String>;
}
