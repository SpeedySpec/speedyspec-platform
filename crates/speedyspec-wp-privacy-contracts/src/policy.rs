//! The privacy policy guide's default text.

/// `WP_Privacy_Policy_Content`, for what the admin's privacy settings page offers.
pub trait PrivacyPolicy {
    /// `WP_Privacy_Policy_Content::get_default_content()`: the suggested policy text, with its filter applied.
    fn default_content(&self) -> String;
}
