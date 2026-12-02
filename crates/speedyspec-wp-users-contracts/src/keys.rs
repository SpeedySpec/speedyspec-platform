//! The container keys the users implementations and their ports bind under.

/// The role definitions' repository ([`RoleStore`](crate::RoleStore)).
pub const ROLE_STORE: &str = "SpeedySpec\\WpUsers\\RoleStore";
/// The role definitions' read surface ([`Roles`](crate::Roles)).
pub const ROLES: &str = "SpeedySpec\\WpUsers\\Roles";
/// [`Capabilities`](crate::Capabilities).
pub const CAPABILITIES: &str = "SpeedySpec\\WpUsers\\Capabilities";
/// [`CapabilityPosts`](crate::CapabilityPosts).
pub const CAPABILITY_POSTS: &str = "SpeedySpec\\WpUsers\\CapabilityPosts";
/// [`CapabilityTerms`](crate::CapabilityTerms).
pub const CAPABILITY_TERMS: &str = "SpeedySpec\\WpUsers\\CapabilityTerms";
/// [`Comments`](crate::Comments).
pub const COMMENTS: &str = "SpeedySpec\\WpUsers\\Comments";
/// [`ObjectMeta`](crate::ObjectMeta).
pub const OBJECT_META: &str = "SpeedySpec\\WpUsers\\ObjectMeta";
/// [`FileMods`](crate::FileMods).
pub const FILE_MODS: &str = "SpeedySpec\\WpUsers\\FileMods";
/// [`Constants`](crate::Constants).
pub const CONSTANTS: &str = "SpeedySpec\\WpUsers\\Constants";
/// [`Sites`](crate::Sites).
pub const SITES: &str = "SpeedySpec\\WpUsers\\Sites";
/// [`UserLookup`](crate::UserLookup).
pub const USER_LOOKUP: &str = "SpeedySpec\\WpUsers\\UserLookup";
/// [`Translator`](crate::Translator).
pub const TRANSLATOR: &str = "SpeedySpec\\WpUsers\\Translator";
/// [`Notices`](crate::Notices).
pub const NOTICES: &str = "SpeedySpec\\WpUsers\\Notices";
/// The users table's repository ([`UserRepository`](crate::UserRepository)).
pub const USER_REPOSITORY: &str = "SpeedySpec\\WpUsers\\UserRepository";
/// The users read surface ([`Users`](crate::Users)).
pub const USERS: &str = "SpeedySpec\\WpUsers\\Users";
/// `get_userdata()` ([`UserById`](crate::UserById)).
pub const USER_BY_ID: &str = "SpeedySpec\\WpUsers\\UserById";
/// `get_user_by()` ([`UserByField`](crate::UserByField)).
pub const USER_BY_FIELD: &str = "SpeedySpec\\WpUsers\\UserByField";
/// `cache_users()` ([`UserCacheWarmer`](crate::UserCacheWarmer)).
pub const USER_CACHE_WARMER: &str = "SpeedySpec\\WpUsers\\UserCacheWarmer";
/// [`Formatting`](crate::Formatting).
pub const FORMATTING: &str = "SpeedySpec\\WpUsers\\Formatting";
/// [`Microtime`](crate::Microtime).
pub const MICROTIME: &str = "SpeedySpec\\WpUsers\\Microtime";
/// [`CacheCleaners`](crate::CacheCleaners).
pub const CACHE_CLEANERS: &str = "SpeedySpec\\WpUsers\\CacheCleaners";
