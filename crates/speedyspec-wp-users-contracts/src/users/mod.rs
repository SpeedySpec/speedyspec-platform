//! Reading users and the current user: the `wp_users` row, `WP_User`'s state, the repository, the read surface, the current user's surface, the user query and counts, pluggable.php's user
//! functions as ports, writing users (the column map, the write surface, `wp_set_password()`'s port), and the ports to unported code (user.php, class-wp-user.php, pluggable.php and
//! ms-functions.php, WordPress 7.2-RC2).

mod current;
mod entity;
mod error;
mod pluggable;
mod ports;
mod query;
mod query_ports;
mod repository;
mod state;
mod surface;
mod write;
mod write_ports;

pub use current::{CurrentUser, CurrentUserGetter, CurrentUserSetter, LoggedInCheck};
pub use entity::{Redacted, USER_COLUMNS, User, UserField};
pub use error::UserWriteError;
pub use pluggable::{UserByField, UserById, UserCacheWarmer};
pub use ports::{CacheCleaners, Formatting, Microtime, SiteFacts};
pub use query::{USER_QUERY_PROPERTIES, UserCounts, UserQueries, UserQueryState};
pub use query_ports::{ActionCounts, CountSchedule, SqlText, UserQueryClauses, UserQueryPosts};
pub use repository::UserRepository;
pub use state::{USER_PROPERTIES, UserState};
pub use surface::Users;
pub use write::{PasswordSetter, UserChanges, UserWriteResult, UserWrites};
pub use write_ports::{
    AdminNotices, AuthCookieRefresh, ErrorObjects, Links, Locales, Mailer, MetaRegistration,
    NewUserNotification, Passwords, RequestValues, Urls, UserPostTypeFacts, UserPosts,
};
