//! `WP_Textdomain_Registry`'s three arrays, as WordPress's own code reads and changes them.
//!
//! The registry's rules work through [`RegistryArrays`] (Repository), so the state can stay where it lives: the PHP
//! object's own properties in a request, or a plain in-memory value in tests and Rust callers. Each operation is one
//! expression of WordPress's `WP_Textdomain_Registry`, named in its documentation. Reads can fail too: PHP raises an
//! error for `isset()` on an object that is not `ArrayAccess`, and the rules stop where WordPress's code stops.

use crate::PortError;

/// A stored path: `Some(dir)` for a string, `None` for `false` or another PHP-falsy value (a failed lookup).
pub type StoredPath = Option<String>;

/// `WP_Textdomain_Registry`'s `$all`, `$current` and `$custom_paths`.
pub trait RegistryArrays {
    /// `isset( $this->current[ $domain ] )`.
    fn current_isset(&self, domain: &str) -> Result<bool, PortError>;

    /// `empty( $this->all[ $domain ] )`.
    fn all_empty(&self, domain: &str) -> Result<bool, PortError>;

    /// `$this->custom_paths[ $domain ]` as a string, when it is set and not null.
    fn custom_path(&self, domain: &str) -> Result<Option<String>, PortError>;

    /// `$this->current[ $domain ]`, when it is set and not null.
    fn current(&self, domain: &str) -> Result<Option<StoredPath>, PortError>;

    /// `$this->all[ $domain ][ $locale ] = $path` (`None` is `false`).
    fn set_all(&mut self, domain: &str, locale: &str, path: Option<&str>) -> Result<(), PortError>;

    /// `$this->current[ $domain ] = $path` (`None` is `false`).
    fn set_current(&mut self, domain: &str, path: Option<&str>) -> Result<(), PortError>;

    /// `$this->all[ $domain ] = array_filter( $this->all[ $domain ] )`, when `$this->all[ $domain ]` is set.
    fn retain_found(&mut self, domain: &str) -> Result<(), PortError>;

    /// `unset( $this->current[ $domain ] )`.
    fn unset_current(&mut self, domain: &str) -> Result<(), PortError>;

    /// `$this->custom_paths[ $domain ] = $path`.
    fn set_custom_path(&mut self, domain: &str, path: &str) -> Result<(), PortError>;
}
