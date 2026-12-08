//! The sections and fields a settings page registers.

/// A section as `add_settings_section()` registers it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettingsSection {
    /// The section id.
    pub id: String,
    /// The section title.
    pub title: String,
    /// The `before_section` markup.
    pub before_section: String,
    /// The `after_section` markup.
    pub after_section: String,
    /// The `section_class` value.
    pub section_class: String,
    /// Whether the section has a callback to render.
    pub has_callback: bool,
}

/// A field as `add_settings_field()` registers it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettingsField {
    /// The field id.
    pub id: String,
    /// The field title.
    pub title: String,
    /// The `label_for` argument.
    pub label_for: String,
    /// The `class` argument.
    pub class: String,
}

/// What a section or field callback printed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderedPart {
    /// The captured HTML.
    pub html: String,
    /// Whether the callback failed.
    pub error: bool,
}

/// The registered sections and fields (`$wp_settings_sections`, `$wp_settings_fields`).
pub trait SettingsSections {
    /// The sections registered for a page, in order.
    fn sections(&self, page: &str) -> Vec<SettingsSection>;

    /// The fields registered for a page's section, in order.
    fn fields(&self, page: &str, section: &str) -> Vec<SettingsField>;

    /// Runs a section's callback and captures its output (`_wp_admin_capture_settings_callback`).
    fn render_section(&self, page: &str, section: &str) -> RenderedPart;

    /// Runs a field's callback and captures its output.
    fn render_field(&self, page: &str, section: &str, field: &str) -> RenderedPart;
}
