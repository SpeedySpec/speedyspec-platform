//! Avatars by email address, as the discussion settings page shows them (link-template.php, WordPress 7.2-RC2).

/// Gravatar-style avatars for an email address.
pub trait Avatars {
    /// `get_avatar_url( $email, [ 'size', 'default', 'force_default' ] )`, its filters included.
    fn avatar_url(&self, email: &str, size: u32, default: &str, force_default: bool) -> String;

    /// `get_avatar( $email, $size, $default )` with `force_default`, its filters included.
    fn avatar_html(&self, email: &str, size: u32, default: &str, force_default: bool) -> String;
}
