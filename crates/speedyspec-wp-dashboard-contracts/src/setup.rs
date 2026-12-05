//! `wp-admin/includes/dashboard.php` and `screen-meta-boxes.php` over `$wp_meta_boxes`, inside an entered screen.

use speedyspec_admin_contracts::AdminContext;
use speedyspec_operation_contracts::Value;

use crate::DashboardError;

/// One registered meta box.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetaBoxEntry {
    /// The box id.
    pub id: String,
    /// The callback, when it is a string.
    pub callback: Option<String>,
}

/// The boxes of one context, in `_wp_admin_meta_box_contexts()` order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetaBoxContext {
    /// The context (`normal`, `side`, `column3`, `column4`).
    pub context: String,
    /// The boxes registered in it.
    pub entries: Vec<MetaBoxEntry>,
}

/// A meta box callback's captured output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapturedBox {
    /// The box id.
    pub id: String,
    /// What the callback printed.
    pub html: String,
    /// Whether the callback failed.
    pub error: bool,
    /// Whether the box has a control callback (`$wp_dashboard_control_callbacks`).
    pub configurable: bool,
}

/// `wp_admin_get_meta_box_layout()`.
#[derive(Clone, Debug, PartialEq)]
pub struct MetaBoxLayout {
    /// Each context with the box ids in the user's order.
    pub contexts: Vec<(String, Vec<String>)>,
    /// Each box id with `{id,title,basename,classes,closed,hidden,pinned,warning}`.
    pub boxes: Vec<(String, Value)>,
}

/// The `screen_layout_columns` answer for the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayoutColumns {
    /// The most columns the screen has.
    pub max: u32,
    /// The default number of columns.
    pub default: u32,
}

/// One box's entry in the Screen Options panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScreenBoxOption {
    /// The box id.
    pub id: String,
    /// `__widget_basename` or the title, unstripped.
    pub title: String,
    /// Whether the user hid it.
    pub hidden: bool,
}

/// `$wp_meta_boxes[$id]` and `get_hidden_meta_boxes()` for a screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScreenBoxes {
    /// Whether `$wp_meta_boxes` has the screen at all.
    pub registered: bool,
    /// Whether it has any box.
    pub any: bool,
    /// The Screen Options entries.
    pub options: Vec<ScreenBoxOption>,
}

/// A dashboard function whose output the route needs, called inside a captured callback.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassicCall {
    /// `wp_dashboard_browser_nag()`.
    BrowserNag,
    /// `_wp_dashboard_recent_comments_row()` for one comment.
    RecentCommentRow {
        /// The comment id.
        comment_id: u64,
    },
}

/// What [`DashboardSetup::preserve`] returns: dropping it restores `$wp_meta_boxes` and
/// `$wp_dashboard_control_callbacks` (Memento).
pub trait DashboardMemento {}

/// The classic dashboard's setup, meta boxes and screen options. The route calls
/// `ScreenScope::capture_action` (admin contracts) for the hooks the dashboard prints, not this port.
pub trait DashboardSetup {
    /// `_wp_admin_snapshot_globals( [ 'wp_meta_boxes', 'wp_dashboard_control_callbacks' ] )`.
    fn preserve(&self) -> Box<dyn DashboardMemento>;
    /// `wp_dashboard_setup()` (`wp_network_dashboard_setup()` or `wp_user_dashboard_setup()` for the network and user
    /// contexts), through `_wp_admin_capture_callback_as`.
    fn set_up(&self, context: AdminContext) -> Result<(), DashboardError>;
    /// `_wp_admin_meta_box_contexts()` over `$wp_meta_boxes[$screen_id]`.
    fn contexts(&self, screen_id: &str) -> Result<Vec<MetaBoxContext>, DashboardError>;
    /// `wp_admin_capture_meta_boxes()`: each box's callback captured on its own, `core_ids` being the boxes core
    /// registers.
    fn capture_boxes(&self, screen_id: &str, core_ids: &[String]) -> Vec<CapturedBox>;
    /// `wp_dequeue_script( 'site-health' )` and its style, as the dashboard page does.
    fn dequeue_site_health(&self);
    /// `wp_admin_get_meta_box_layout()`.
    fn layout(&self, screen_id: &str) -> Result<MetaBoxLayout, DashboardError>;
    /// The `screen_layout_columns` filter, `add_option` and `get_option` for the screen's column count; `None` when
    /// the screen has no columns.
    fn layout_columns(&self) -> Result<Option<LayoutColumns>, DashboardError>;
    /// `wp_is_meta_box_reordering_enabled()`.
    fn reordering_enabled(&self) -> Result<bool, DashboardError>;
    /// `$screen->show_screen_options()`, cached per screen.
    fn show_screen_options(&self) -> Result<bool, DashboardError>;
    /// `$wp_meta_boxes[$id]` and `get_hidden_meta_boxes()`.
    fn screen_boxes(&self, screen_id: &str) -> Result<ScreenBoxes, DashboardError>;
    /// `_wp_dashboard_has_received_comments()`; it may write its option.
    fn has_received_comments(&self) -> Result<bool, DashboardError>;
    /// `wp_dashboard_on_this_day_get_posts()`: the post ids.
    fn on_this_day_posts(&self) -> Result<Vec<u64>, DashboardError>;
    /// `wp_admin_capture_callback()['html']` for one dashboard function.
    fn classic_html(&self, call: ClassicCall) -> Result<String, DashboardError>;
}
