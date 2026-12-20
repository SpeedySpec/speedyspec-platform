//! The ports to code that is not ported yet (Adapter): users, taxonomy, comments, rewrite, uploads, the theme,
//! revisions and the database's column charsets. The PHP adapters call WordPress's own functions; Rust adapters
//! replace them as each seam is ported, and PHP may replace any of them.
//!
//! Each method stands for the WordPress function its doc names, that function's own hooks, cache writes and statements
//! included, so query counts and hook order match. A callback's failure comes back as [`PostError::Hook`], and the use
//! case stops there, as WordPress would. Options go through `speedyspec-wp-options-contracts` and cron through
//! `speedyspec-wp-cron-contracts`, so they have no port here.

use speedyspec_php_serialize::PhpValue;
use speedyspec_wp_hooks_contracts::HookValue;

use crate::{Post, PostError, PostId, PostTypeName};

/// The admin menu function `_add_post_type_submenus()` calls (wp-admin/includes/plugin.php).
pub trait AdminMenu {
    /// `add_submenu_page( $parent_slug, $page_title, $menu_title, $capability, $menu_slug )`, each value as the post
    /// type object holds it.
    fn add_submenu_page(
        &self,
        parent_slug: &PhpValue,
        page_title: &PhpValue,
        menu_title: &PhpValue,
        capability: &PhpValue,
        menu_slug: &[u8],
    ) -> Result<(), PostError>;
}

/// The users functions the post functions call (user.php, capabilities.php, pluggable.php).
pub trait Users {
    /// `is_user_logged_in()` (pluggable).
    fn is_user_logged_in(&self) -> Result<bool, PostError>;
    /// `get_current_user_id()`: 0 when nobody is logged in. `Err` carries a `determine_current_user` callback's
    /// failure.
    fn get_current_user_id(&self) -> Result<u64, PostError>;
    /// `current_user_can( $capability, ...$args )`, with the capability as PHP holds it (a post type's or taxonomy's
    /// `cap` property may hold anything a plugin put there) and the arguments after it: none for
    /// `current_user_can( $post_type_object->cap->publish_posts )`, the post id for
    /// `current_user_can( 'publish_post', $post_id )`.
    fn current_user_can(&self, capability: &PhpValue, args: &[PhpValue])
    -> Result<bool, PostError>;
}

/// The taxonomy functions the post functions call (taxonomy.php, post.php's term wrappers, class-wp-post.php).
///
/// Taxonomy names are UTF-8: PHP keys them by bytes, so the adapter decides how a non-UTF-8 name maps (none is
/// registered when every name went through `sanitize_key()`).
pub trait Taxonomy {
    /// `update_object_term_cache( $object_ids, $object_type )`: `object_types` are the values of the array
    /// `_prime_post_caches()` builds with `array_unique( array_map( 'get_post_type', $ids ) )`, so `false` for an id
    /// with no post.
    fn update_object_term_cache(
        &self,
        ids: &[PostId],
        object_types: &[PhpValue],
    ) -> Result<(), PostError>;
    /// `clean_object_term_cache( $object_ids, $object_type )`.
    fn clean_object_term_cache(&self, ids: &[PostId], object_type: &str) -> Result<(), PostError>;
    /// `WP_Post::__get()`'s `post_category` and `tags_input` branch for `post` (a `WP_Post`): when
    /// `is_object_in_taxonomy( $post->post_type, $taxonomy )`, `wp_list_pluck( get_the_terms( $post, $taxonomy ),
    /// $field )`; an empty list or a `WP_Error` gives `array()`. `post_category` is `( 'category', 'term_id' )` and
    /// `tags_input` `( 'post_tag', 'name' )`.
    fn post_term_fields(
        &self,
        post: &PhpValue,
        taxonomy: &str,
        field: &str,
    ) -> Result<PhpValue, PostError>;
    /// `wp_set_object_terms( $object_id, $terms, $taxonomy, $append )`: what it returns (the term taxonomy ids or a
    /// `WP_Error`), as PHP holds it. The post term wrappers (`wp_set_post_terms()` and its callers) end here.
    fn set_object_terms(
        &self,
        post: PostId,
        terms: &PhpValue,
        taxonomy: &str,
        append: bool,
    ) -> Result<PhpValue, PostError>;
    /// The names of `get_object_taxonomies( $post_type )`, in registration order. `get_object_taxonomies()` runs no
    /// hooks, so asking for names and for objects ([`Taxonomy::default_terms`]) apart is not observable.
    fn object_taxonomies(&self, post_type: &PostTypeName) -> Result<Vec<String>, PostError>;
    /// The names of the taxonomies in `get_object_taxonomies( $post_type, 'object' )` whose `default_term` is not
    /// empty, in registration order: the ones `wp_insert_post()` gives a default term. `wp_publish_post()` also
    /// handles `category` whether or not it has a `default_term` (post.php 5661-5685), so its use case walks
    /// [`Taxonomy::object_taxonomies`] and takes `category` and these.
    fn default_terms(&self, post_type: &PostTypeName) -> Result<Vec<String>, PostError>;
    /// `get_taxonomy( $taxonomy )`: `None` where it returns `false`; otherwise its `cap->assign_terms`, as PHP holds
    /// it, which `wp_insert_post()`'s `tax_input` checks with `current_user_can()`.
    fn assign_terms_cap(&self, taxonomy: &str) -> Result<Option<PhpValue>, PostError>;
    /// `wp_get_object_terms( $post_id, $taxonomies, $args )`: what it returns, as PHP holds it. `taxonomies` is a name
    /// or a list of names, as the caller passed it.
    fn get_object_terms(
        &self,
        post: PostId,
        taxonomies: &PhpValue,
        args: &PhpValue,
    ) -> Result<PhpValue, PostError>;
    /// `is_taxonomy_hierarchical( $taxonomy )`.
    fn is_taxonomy_hierarchical(&self, taxonomy: &str) -> Result<bool, PostError>;
    /// `get_object_taxonomies( $post_type, 'objects' )`: each taxonomy's name and its `WP_Taxonomy`, as hooks carry
    /// it (`update_post_term_count_statuses` receives the object), in registration order.
    fn taxonomy_objects(
        &self,
        post_type: &PostTypeName,
    ) -> Result<Vec<(String, HookValue)>, PostError>;
    /// `wp_update_term_count( $terms, $taxonomy )`, with the term taxonomy ids as PHP holds them.
    fn update_term_count(&self, tt_ids: &PhpValue, taxonomy: &str) -> Result<(), PostError>;
    /// `wp_lazyload_term_meta( $term_ids )`.
    fn lazyload_term_meta(&self, term_ids: &[i64]) -> Result<(), PostError>;
    /// `get_the_terms( $post, $taxonomy )`: the terms, `false` or a `WP_Error`, as PHP holds them.
    /// `wp_update_post()` compares `tags_input` with their names; `wp_publish_post()` checks them for emptiness.
    fn get_the_terms(&self, post: PostId, taxonomy: &str) -> Result<PhpValue, PostError>;
    /// `is_object_in_taxonomy( $post_type, $taxonomy )`.
    fn is_object_in_taxonomy(
        &self,
        post_type: &PostTypeName,
        taxonomy: &str,
    ) -> Result<bool, PostError>;
    /// `wp_delete_object_term_relationships( $post_id, $taxonomies )`.
    fn delete_object_term_relationships(
        &self,
        post: PostId,
        taxonomies: &[String],
    ) -> Result<(), PostError>;
    /// `has_term( $term, $taxonomy, $post )`, `term` and `post` as the caller passed them.
    fn has_term(&self, term: &PhpValue, taxonomy: &str, post: &PhpValue)
    -> Result<bool, PostError>;
    /// `get_term_by( $field, $value, $taxonomy )`: the term, `false` or a `WP_Error`, as PHP holds it.
    fn term_by(&self, field: &str, value: &[u8], taxonomy: &str) -> Result<PhpValue, PostError>;
    /// `get_term_link( $term )`: the URL or a `WP_Error`, as PHP holds it.
    fn term_link(&self, term: &PhpValue) -> Result<PhpValue, PostError>;
    /// `get_taxonomy( $taxonomy )->object_type`; `None` for a taxonomy that is not registered.
    fn taxonomy_object_type(&self, taxonomy: &str) -> Result<Option<PhpValue>, PostError>;
}

/// The comment functions the post functions call (comment.php, and post.php's comment trashing, which stays
/// WordPress's with the comment statements it sends).
pub trait Comments {
    /// `get_default_comment_status( $post_type, $comment_type )`: `comment` for `comment_status`, `pingback` for
    /// `ping_status`. What its filter returns, as PHP holds it.
    fn default_comment_status(
        &self,
        post_type: &PostTypeName,
        comment_type: &str,
    ) -> Result<PhpValue, PostError>;
    /// `clean_comment_cache( $ids )`, which `wp_trash_post_comments()` and `wp_untrash_post_comments()` call with
    /// the ids of the comments whose status they changed.
    fn clean_comment_cache(&self, ids: &[i64]) -> Result<(), PostError>;
    /// `trackback( $trackback_url, $title, $excerpt, $post_id )`, which `trackback_url_list()` calls for each URL.
    fn trackback(
        &self,
        url: &[u8],
        title: &[u8],
        excerpt: &[u8],
        post_id: i64,
    ) -> Result<(), PostError>;
    /// `wp_delete_post()`'s comment loop (post.php 4118-4124): `SELECT comment_ID FROM {comments} WHERE
    /// comment_post_ID = %d ORDER BY comment_ID DESC` through `$wpdb->get_col()`, then `wp_delete_comment( $id, true
    /// )` for each id, in that order.
    fn delete_post_comments(&self, post: PostId) -> Result<(), PostError>;
    /// `wp_defer_comment_counting( $defer )`; `false` flushes the deferred counts (`wp_update_comment_count( null,
    /// true )`).
    fn defer_counting(&self, defer: bool) -> Result<(), PostError>;
}

/// The rewrite functions the post functions call (link-template.php).
pub trait Rewrite {
    /// `get_permalink( $post_id )`, for the GUID: `None` where it returns `false`.
    fn permalink(&self, post: PostId) -> Result<Option<Vec<u8>>, PostError>;
    /// Whether `$wp_rewrite->get_extra_permastruct( $name )` is non-empty; `false` without `$wp_rewrite`.
    fn extra_permastruct(&self, name: &str) -> Result<bool, PostError>;
}

/// The media and file functions the attachment functions call (functions.php, media.php), and the one query
/// `wp_delete_attachment_files()` runs on the meta table.
pub trait Uploads {
    /// `wp_delete_file_from_directory( $file, $directory )` (functions.php): whether the file, inside the directory,
    /// was deleted (or was not there).
    fn delete_file_from_directory(&self, file: &[u8], directory: &[u8]) -> Result<bool, PostError>;
    /// `clean_dirsize_cache( $path )` (functions.php), which `wp_delete_attachment()` calls on a multisite.
    fn clean_dirsize_cache(&self, path: &[u8]) -> Result<(), PostError>;
    /// Whether `wp_get_attachment_image( $attachment_id, $size )` (media.php) answers anything: `set_post_thumbnail()`
    /// keeps a thumbnail only when it does.
    fn attachment_image(&self, attachment: i64, size: &PhpValue) -> Result<bool, PostError>;
    /// Whether another attachment's `_wp_attachment_metadata` names `thumb` (`wp_delete_attachment_files()`'s
    /// `meta_value LIKE` query on the meta table, `post_id <> except`): the thumbnail is then kept.
    fn thumbnail_shared(&self, thumb: &[u8], except: PostId) -> Result<bool, PostError>;
    /// `wp_get_upload_dir()` (functions.php): the uploads base directory and URL, and whether it reported an error.
    fn upload_dir(&self) -> Result<UploadDir, PostError>;
    /// `path_join( $base, $path )` (functions.php), for an original image beside its scaled copy.
    fn path_join(&self, base: &[u8], path: &[u8]) -> Result<Vec<u8>, PostError>;
    /// `wp_check_filetype( $file )['ext']` (functions.php): the extension the allowed MIME types (after the
    /// `upload_mimes` filter) give the file name; `None` where it is `false`.
    fn file_extension(&self, file: &[u8]) -> Result<Option<Vec<u8>>, PostError>;
    /// `wp_get_audio_extensions()` (media.php), after its filter, as PHP holds it.
    fn audio_extensions(&self) -> Result<PhpValue, PostError>;
    /// `wp_get_video_extensions()` (media.php), after its filter, as PHP holds it.
    fn video_extensions(&self) -> Result<PhpValue, PostError>;
    /// `wp_get_attachment_image_url( $attachment_id, $size )` (media.php), as PHP holds the answer.
    fn attachment_image_url(&self, attachment: i64, size: &PhpValue)
    -> Result<PhpValue, PostError>;
}

/// The site and request functions the attachment functions call (load.php, link-template.php, rewrite.php,
/// post-template.php).
pub trait SiteUrls {
    /// `is_ssl()`.
    fn is_ssl(&self) -> Result<bool, PostError>;
    /// `is_admin()`.
    fn is_admin(&self) -> Result<bool, PostError>;
    /// `is_multisite()`.
    fn is_multisite(&self) -> Result<bool, PostError>;
    /// `$GLOBALS['pagenow']`, `None` where unset.
    fn pagenow(&self) -> Result<Option<Vec<u8>>, PostError>;
    /// `set_url_scheme( $url )`, as PHP holds the answer.
    fn set_url_scheme(&self, url: &PhpValue) -> Result<PhpValue, PostError>;
    /// `home_url( $path )`.
    fn home_url(&self, path: &[u8]) -> Result<Vec<u8>, PostError>;
    /// `includes_url( $path )`.
    fn includes_url(&self, path: &[u8]) -> Result<Vec<u8>, PostError>;
    /// `url_to_postid( $url )`: `0` where it finds none.
    fn url_to_postid(&self, url: &[u8]) -> Result<u64, PostError>;
    /// `get_the_guid( $post )`, as PHP holds the answer (after its filter).
    fn the_guid(&self, post: PostId) -> Result<PhpValue, PostError>;
    /// `add_query_arg( $key, $value, $url )`.
    fn add_query_arg(&self, key: &str, value: &[u8], url: &[u8]) -> Result<Vec<u8>, PostError>;
    /// `remove_query_arg( $key, $url )`.
    fn remove_query_arg(&self, key: &str, url: &[u8]) -> Result<Vec<u8>, PostError>;
}

/// What `wp_get_upload_dir()` answers that the attachment functions read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UploadDir {
    /// `$uploads['basedir']`.
    pub basedir: Vec<u8>,
    /// `$uploads['baseurl']`.
    pub baseurl: Vec<u8>,
    /// `false !== $uploads['error']`: the directory could not be made or written.
    pub error: bool,
}

/// The theme functions the post functions call (theme.php, class-wp-theme.php).
pub trait Theme {
    /// `wp_get_theme()->get_page_templates( $post )`, with `$post->page_template` set to `page_template`: the
    /// templates, file name to name, as PHP holds them after the `theme_{$post_type}_templates` filter.
    fn page_templates(&self, post: &Post, page_template: &PhpValue) -> Result<PhpValue, PostError>;
    /// `current_theme_supports( $feature, $arg )`: `post-thumbnails` for a post type, or for `attachment:audio` and
    /// `attachment:video`.
    fn current_theme_supports(&self, feature: &str, arg: &str) -> Result<bool, PostError>;
}

/// The revision functions the post functions call (revision.php), which phase 6 ports.
pub trait Revisions {
    /// `wp_save_post_revision( $post_id )`.
    fn save_post_revision(&self, post: PostId) -> Result<(), PostError>;
    /// `wp_delete_post_revision( $revision_id )`, which `wp_delete_post()` calls for each revision.
    fn delete_post_revision(&self, revision: PostId) -> Result<(), PostError>;
}

/// The database's column charsets, for `wp_insert_post()`'s emoji check.
pub trait Charset {
    /// `$wpdb->get_col_charset( $table, $column )`, its `pre_get_col_charset` filter included: the charset name
    /// (`utf8mb4`, `utf8`, `utf8mb3`), `None` where it returns `false` or a `WP_Error`. `wp_insert_post()` encodes
    /// emoji in `post_title`, `post_content` and `post_excerpt` with `wp_encode_emoji()` when it is `utf8` or
    /// `utf8mb3`.
    fn col_charset(&self, table: &str, column: &str) -> Result<Option<String>, PostError>;
}
