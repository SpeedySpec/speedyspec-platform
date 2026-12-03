//! Reading users and the current user: the `wp_users` row, `WP_User`'s state, the repository, the read surface, the current user's surface, pluggable.php's user
//! functions as ports, and the ports to unported code (user.php, class-wp-user.php, pluggable.php and
//! ms-functions.php, WordPress 7.2-RC2).

mod current;
mod entity;
mod error;
mod pluggable;
mod ports;
mod repository;
mod state;
mod surface;

pub use current::{CurrentUser, CurrentUserGetter, CurrentUserSetter, LoggedInCheck};
pub use entity::{Redacted, USER_COLUMNS, User, UserField};
pub use error::UserWriteError;
pub use pluggable::{UserByField, UserById, UserCacheWarmer};
pub use ports::{CacheCleaners, Formatting, Microtime, SiteFacts};
pub use repository::UserRepository;
pub use state::{USER_PROPERTIES, UserState};
pub use surface::Users;
