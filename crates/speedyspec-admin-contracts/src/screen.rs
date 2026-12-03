//! What a classic screen renders into: the captured scripts and styles, and the screen's parts.

use speedyspec_operation_contracts::Value;

use crate::CapturedOutput;

/// One script or style a classic screen enqueued, as the router serves it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapturedAsset {
    pub handle: String,
    pub src: String,
    /// Whether `src` is on the site's own origin.
    pub same_origin: bool,
    /// Inline data printed before the script (`wp_localize_script()`).
    pub data: String,
    /// Inline code printed before the asset.
    pub before: String,
    /// Inline code printed after the asset.
    pub after: String,
    pub translations: String,
    /// A style's media attribute.
    pub media: String,
}

impl CapturedAsset {
    /// `{handle, src, sameOrigin, data, before, after, translations, media}`.
    pub fn to_value(&self) -> Value {
        Value::map([
            ("handle", Value::from(self.handle.as_str())),
            ("src", Value::from(self.src.as_str())),
            ("sameOrigin", Value::Bool(self.same_origin)),
            ("data", Value::from(self.data.as_str())),
            ("before", Value::from(self.before.as_str())),
            ("after", Value::from(self.after.as_str())),
            ("translations", Value::from(self.translations.as_str())),
            ("media", Value::from(self.media.as_str())),
        ])
    }
}

/// What `wp_admin_capture_assets()` collected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapturedAssets {
    pub scripts: Vec<CapturedAsset>,
    pub styles: Vec<CapturedAsset>,
    pub ajaxurl: String,
}

/// A classic screen rendered for the detached admin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScreenRender {
    pub title: String,
    pub body: String,
    pub head: String,
    pub footer: String,
    pub notices: Vec<CapturedOutput>,
    pub scripts: Vec<CapturedAsset>,
    pub styles: Vec<CapturedAsset>,
    /// The screen's id.
    pub screen: String,
}
