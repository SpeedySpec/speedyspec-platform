//! The current screen port and its plain value.

use std::collections::BTreeMap;

/// The parts of a `WP_Screen` the admin shell reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScreenInfo {
    /// `WP_Screen::$id`.
    pub id: String,
    /// `WP_Screen::$base`.
    pub base: String,
    /// `WP_Screen::$post_type`.
    pub post_type: String,
    /// `WP_Screen::$taxonomy`.
    pub taxonomy: String,
}

/// The current screen: `WP_Screen::get()` and `set_current_screen()`.
pub trait Screens {
    /// `WP_Screen::get( $screen_id )` with the classic base and post type rules of `wp_admin_set_classic_screen()`,
    /// then `set_current_screen()`, which fires `current_screen`. The error carries the failure; the previous screen
    /// stays current.
    fn set_current(
        &self,
        screen_id: &str,
        query: &BTreeMap<String, String>,
        hook_suffix: &str,
    ) -> Result<ScreenInfo, String>;

    /// The current screen, if one is set.
    fn current(&self) -> Option<ScreenInfo>;

    /// Makes `previous` the current screen again (none clears it).
    fn restore(&self, previous: Option<ScreenInfo>);

    /// `WP_Screen::get( $hook_suffix )->id`, without making that screen current.
    fn id_for_hook(&self, hook_suffix: &str) -> String;
}
