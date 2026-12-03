//! WordPress's nonces for the current user (pluggable.php, WordPress 7.2-RC2).

/// `wp_create_nonce()` and `wp_verify_nonce()`, for the current user and session.
pub trait Nonces {
    /// `wp_create_nonce( $action )`.
    fn create(&self, action: &str) -> String;
    /// `wp_verify_nonce( $nonce, $action )`: `Some(1)` when it was made in the current tick, `Some(2)` in the one
    /// before, `None` when it is not valid.
    fn verify(&self, nonce: &str, action: &str) -> Option<u8>;
}
