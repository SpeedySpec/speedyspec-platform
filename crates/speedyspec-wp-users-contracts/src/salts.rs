//! WordPress's keys and salts (pluggable.php, WordPress 7.2-RC2): the Rust surface that fails closed, and the
//! pluggable ports PHP may rebind.

use speedyspec_wp_hooks_contracts::HookValue;

use crate::{Redacted, UserError};

/// The site's keys and salts, from Rust.
///
/// Where WordPress falls back to a stored option and then to a constant default, this surface fails closed: a key
/// that is only a stand-in is never answered.
pub trait Keys {
    /// `wp_salt( $scheme )` (pluggable.php L2594-L2707) after the `salt` filter: the scheme's key followed by its
    /// salt, concatenated as `wp_salt()` returns `$key . $salt`. For `auth`, `secure_auth`, `logged_in` and `nonce`
    /// with both from secrets, that is 128 characters: a 64-character key, then a 64-character salt.
    /// [`UserError::Secrets(_)`](UserError::Secrets) when the key is a stand-in, such as the default
    /// `put your unique phrase here`, never the stand-in itself.
    fn salt(&self, scheme: &str) -> Result<Redacted, UserError>;

    /// `wp_hash( $data, $scheme, $algo )` (pluggable.php L2730-L2746): the keyed hash of `data` under the `scheme`'s
    /// salt, as lowercase hex. Fails as [`Keys::salt`] does.
    fn hash(&self, data: &[u8], scheme: &str, algo: &str) -> Result<String, UserError>;

    /// Whether every scheme's key came from a constant or a secret this request, so nothing signed here rests on a
    /// stand-in.
    fn available(&self) -> Result<bool, UserError>;
}

/// `wp_salt( $scheme )` (pluggable.php L2594-L2707) as a port PHP may rebind. The neutral answer, when PHP binds
/// nothing, is that the Rust [`Keys`] computes it.
pub trait SaltSource {
    /// What `wp_salt()` returns for `scheme`, as the caller passed it.
    fn wp_salt(&self, scheme: &HookValue) -> Result<HookValue, UserError>;
}

/// `wp_hash( $data, $scheme, $algo )` (pluggable.php L2730-L2746) as a port PHP may rebind. The neutral answer, when
/// PHP binds nothing, is that the Rust [`Keys`] computes it.
pub trait KeyedHasher {
    /// What `wp_hash()` returns for the arguments, as the caller passed them.
    fn wp_hash(
        &self,
        data: &HookValue,
        scheme: &HookValue,
        algo: &HookValue,
    ) -> Result<HookValue, UserError>;
}
