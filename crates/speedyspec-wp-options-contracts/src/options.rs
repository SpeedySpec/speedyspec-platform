//! [`Options`]: the option API other seams call, [`ConditionalOptions`], its compare-and-swap extension, and
//! [`NetworkOptions`], the network-scoped option functions (the ports; the options seam's `OptionsApi` implements
//! all three).

use speedyspec_wp_hooks_contracts::HookValue;

use crate::{ConditionalWrite, OptionsError};

/// WordPress's option functions, one method per `option.php` function, with every filter and action WordPress runs.
///
/// Arguments are PHP's: `$autoload` stays a value (`null`, a bool or a string), because `update_option` treats `null`
/// apart from every other value.
pub trait Options {
    /// `get_option( $option, $default_value )`; `default` `None` is a call with one argument.
    fn get_option(&self, name: &str, default: Option<HookValue>)
    -> Result<HookValue, OptionsError>;

    /// `add_option( $option, $value, $deprecated, $autoload )`. Pass `HookValue::Str(String::new())` for
    /// `$deprecated` and `HookValue::Null` for `$autoload` to call it as WordPress's defaults do.
    fn add_option(
        &self,
        name: &str,
        value: HookValue,
        deprecated: HookValue,
        autoload: HookValue,
    ) -> Result<bool, OptionsError>;

    /// `update_option( $option, $value, $autoload )`; `HookValue::Null` is the default `$autoload`.
    fn update_option(
        &self,
        name: &str,
        value: HookValue,
        autoload: HookValue,
    ) -> Result<bool, OptionsError>;

    /// `delete_option( $option )`.
    fn delete_option(&self, name: &str) -> Result<bool, OptionsError>;
}

/// [`Options`] for compare-and-swap writers that read, change and write back an option other processes change too
/// (cron's `cron` option): read the stored bytes, compare them with what was read, and write only where they are
/// unchanged (Interface Segregation: general callers depend on [`Options`] alone).
pub trait ConditionalOptions: Options {
    /// `update_option( $option, $value, $autoload )`, whose write happens only where the option's stored bytes are
    /// still `expected` (`None`: the option was absent, so the write inserts and never overwrites).
    ///
    /// A caller whose read disagrees with this process's caches (it expected a row the caches say is missing, or the
    /// reverse) gets [`ConditionalWrite::Conflict`] without a write, and reloads.
    fn update_option_if(
        &self,
        name: &str,
        expected: Option<&[u8]>,
        value: HookValue,
        autoload: HookValue,
    ) -> Result<ConditionalWrite, OptionsError>;

    /// The bytes the repository holds for `name`, with no hook and no cache; `None` when there is no row.
    fn stored_bytes(&self, name: &str) -> Result<Option<Vec<u8>>, OptionsError>;

    /// Drops what this process's object cache holds for `name`: the single option, its slot in `alloptions` and its
    /// `notoptions` entry. The next `get_option` reads the repository.
    fn forget_cached(&self, name: &str) -> Result<(), OptionsError>;

    /// The bytes `update_option` would store for `value` (`maybe_serialize`).
    fn serialized_form(&self, value: &HookValue) -> Result<Vec<u8>, OptionsError>;
}

/// WordPress's network option functions, one method per `option.php` function, with every filter and action
/// WordPress runs (Interface Segregation: callers that need no network scope depend on [`Options`] alone).
///
/// A `network_id` of `None` is PHP's `null`: the current network. `get_site_option`, `add_site_option`,
/// `update_site_option` and `delete_site_option` are wrappers that pass `null`, so they are these methods with
/// `None`.
pub trait NetworkOptions {
    /// `get_network_option( $network_id, $option, $default_value )`; `default` `None` is a call with two arguments
    /// (the default is `false`).
    fn get_network_option(
        &self,
        network_id: Option<u64>,
        name: &str,
        default: Option<HookValue>,
    ) -> Result<HookValue, OptionsError>;

    /// `add_network_option( $network_id, $option, $value )`: an existing option is not updated; `false` then.
    fn add_network_option(
        &self,
        network_id: Option<u64>,
        name: &str,
        value: HookValue,
    ) -> Result<bool, OptionsError>;

    /// `update_network_option( $network_id, $option, $value )`: adds the option when it does not exist yet.
    fn update_network_option(
        &self,
        network_id: Option<u64>,
        name: &str,
        value: HookValue,
    ) -> Result<bool, OptionsError>;

    /// `delete_network_option( $network_id, $option )`.
    fn delete_network_option(
        &self,
        network_id: Option<u64>,
        name: &str,
    ) -> Result<bool, OptionsError>;
}
