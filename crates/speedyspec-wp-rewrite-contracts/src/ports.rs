use speedyspec_routing::{QueryVars, Rule};
use speedyspec_wp_hooks_contracts::HookValue;

use crate::{
    PageRow, PostQuery, PostRef, PostStatusFlags, PregMatch, QueryableTaxonomy, RandomablePostType,
    RewriteError, RewriteState, UrlParts,
};

/// Where `WP_Rewrite`'s state lives between calls (in PHP, the `$wp_rewrite` object).
pub trait RewriteStateSource {
    /// The current state; an error when it cannot be read, in which case the caller must not store over it.
    fn load(&self) -> Result<RewriteState, RewriteError>;
    /// The rules alone (`load()` may leave them out, since only rule generation reads them back).
    fn load_rules(&self) -> Result<Option<Vec<Rule>>, RewriteError> {
        Ok(self.load()?.rules)
    }
    /// Replaces the stored state.
    fn store(&self, state: &RewriteState);
    /// The object hooks receive as `$wp_rewrite` (`generate_rewrite_rules` passes it by reference).
    fn hook_value(&self) -> HookValue;
}

/// `site_url()`. `home_url()` is [`Permalinks::home_url`]. An error carries what a filter threw.
pub trait SiteUrls {
    /// `site_url()`.
    fn site_url(&self) -> Result<String, RewriteError>;
}

/// `is_multisite() && is_main_site()`, which adds the signup and activation rules.
pub trait Multisite {
    /// Whether this is the main site of a multisite network.
    fn is_multisite_main_site(&self) -> bool;
}

/// `did_action( 'wp_loaded' )`.
pub trait WpLoaded {
    /// Whether `wp_loaded` has fired.
    fn did_wp_loaded(&self) -> bool;
}

/// What the rewrite rules read from post types. Reading post types belongs to the posts port; until it is wired here,
/// PHP answers.
pub trait PostTypes {
    /// `get_post_types( array( '_builtin' => false ) )`, each with `is_post_type_hierarchical()`.
    fn custom_post_types(&self) -> Vec<(String, bool)>;
    /// `get_post_types( array( 'randomable' => true ), 'objects' )`, in registration order; an error carries what
    /// reading them threw.
    fn randomable_post_types(&self) -> Result<Vec<RandomablePostType>, RewriteError>;
    /// `get_post_types( array(), 'objects' )`'s non-empty `query_var`s, as `(query_var, post type)` pairs in
    /// registration order (`url_to_postid()` reads them).
    fn query_vars(&self) -> Result<Vec<(String, String)>, RewriteError>;
}

/// `get_taxonomies( array( 'publicly_queryable' => true ), 'objects' )`. Reading taxonomies belongs to the taxonomy
/// port; until it exists, PHP answers. An error carries what reading them threw.
pub trait Taxonomies {
    /// Taxonomies registered as publicly queryable.
    fn publicly_queryable(&self) -> Result<Vec<QueryableTaxonomy>, RewriteError>;
}

/// Whether a published post sits at a path: `get_page_by_path( $path, OBJECT, $post_type )` is a `WP_Post` and
/// `is_post_publicly_viewable()` says yes. Reading posts belongs to the posts port; until it exists, PHP answers. An
/// error carries what the lookup threw.
pub trait ViewablePosts {
    /// Whether a viewable post sits at `path`.
    fn viewable_at(&self, path: &str, post_type: &str) -> Result<bool, RewriteError>;
}

/// `wp_is_random_content_redirect_enabled()`, from query.php: the `wp_enable_random_content_redirect` filter.
/// Queries are not ported yet, so PHP answers.
pub trait RandomContentRedirects {
    /// Whether random content redirects are enabled.
    fn enabled(&self) -> Result<bool, RewriteError>;
}

/// Translations in the site language, which the i18n port will own; until it exists, PHP answers.
pub trait SiteTranslations {
    /// `_x( 'random', 'random content permalink base' )` in the site language: `switch_to_locale( get_locale() )`
    /// around it, and `restore_previous_locale()` after when the switch happened. An error carries what translating
    /// threw.
    fn random_base(&self) -> Result<String, RewriteError>;
}

/// `$wp->add_query_var()`, which `add_endpoint` calls.
pub trait PublicQueryVars {
    /// Registers a public query variable. An error carries what `$wp->add_query_var()` threw (PHP's own `Error` when
    /// there is no `$wp`).
    fn add_query_var(&self, name: &str) -> Result<(), RewriteError>;
    /// `$wp->public_query_vars`, its string entries (`url_to_postid()` compares keys to them strictly).
    fn public_query_vars(&self) -> Result<Vec<String>, RewriteError>;
}

/// The options `WP_Rewrite` reads and writes.
pub trait RewriteOptions {
    /// `get_option( $name )` as text; `None` for `false` or a value that is not text.
    fn get(&self, name: &str) -> Result<Option<String>, RewriteError>;
    /// `get_option( $name )` when it `is_string()`; `None` for any other value, integers included.
    fn get_string(&self, name: &str) -> Result<Option<String>, RewriteError>;
    /// `get_option( 'rewrite_rules' )` as rules; `None` when it is empty or not an array.
    fn rules(&self) -> Result<Option<Vec<Rule>>, RewriteError>;
    /// Stores the rewrite rules.
    fn set_rules(&self, rules: &[Rule]) -> Result<(), RewriteError>;
    /// Deletes the stored rewrite rules.
    fn delete_rules(&self) -> Result<(), RewriteError>;
    /// `update_option( $name, $value )`.
    fn update(&self, name: &str, value: &str) -> Result<(), RewriteError>;
}

/// Reading pages for URI resolution: `get_pages()`, `get_page_hierarchy()` and `get_page_uri()`.
pub trait PageHierarchy {
    /// Every page, as `get_pages()` returns them.
    fn pages(&self) -> Result<Vec<PageRow>, RewriteError>;
    /// The attachments whose parent is `parent`.
    fn attachments_of(&self, parent: u64) -> Result<Vec<PageRow>, RewriteError>;
    /// `get_page_hierarchy()`: the IDs of `pages` in hierarchy order.
    fn hierarchy(&self, pages: &[PageRow]) -> Result<Vec<u64>, RewriteError>;
    /// `get_page_uri()` for the page `id`.
    fn page_uri(&self, id: u64) -> Result<String, RewriteError>;
}

/// Looking posts up by path and reading post statuses, for `url_to_postid()`.
pub trait PostLookup {
    /// `get_page_by_path( $path, OBJECT, $post_type )` when it is a `WP_Post` (`wp_resolve_numeric_slug_conflicts()`'s
    /// check); `None` otherwise.
    fn page_by_path(&self, path: &str, post_type: &str) -> Result<Option<PostRef>, RewriteError>;
    /// `get_page_by_path( $path )` as the verbose page check reads it (`WP::parse_request()`, `url_to_postid()`):
    /// `None` when the result is falsy (`! $page`), else its `post_status`.
    fn verbose_page_status(&self, path: &str) -> Result<Option<String>, RewriteError>;
    /// `get_post_status_object( $status )`, reduced to the flags rewriting reads.
    fn post_status_object(&self, status: &str) -> Result<Option<PostStatusFlags>, RewriteError>;
    /// `get_post( $id ) instanceof WP_Post`.
    fn post_exists(&self, id: u64) -> Result<bool, RewriteError>;
    /// `new WP_Query( $query )`'s post ID when it found posts and `is_singular`, else 0 (`url_to_postid()`'s query).
    fn first_post_id(&self, query: &PostQuery) -> Result<u64, RewriteError>;
}

/// URL helpers over the site's permalink settings. An error carries what a filter threw.
pub trait Permalinks {
    /// `home_url( $path )`; `home_url()` is `home_url( "" )`.
    fn home_url(&self, path: &str) -> Result<String, RewriteError>;
    /// `set_url_scheme( $url, $scheme )`.
    fn set_url_scheme(&self, url: &str, scheme: Option<&str>) -> Result<String, RewriteError>;
}

/// Matches one pattern as `preg_match( "#^$pattern#", $subject, $matches )` does (Strategy). In PHP, PCRE itself.
///
/// Patterns and subjects are bytes: rule keys need not be UTF-8, and a URL-decoded path often is not.
pub trait RuleMatcher {
    /// `preg_match()`'s answer for `pattern` over `subject`; an error carries what PHP threw.
    fn captures(&self, pattern: &[u8], subject: &[u8]) -> Result<PregMatch, RewriteError>;
}

/// PHP's `parse_url()` and `parse_str()` (Strategy): in PHP, PHP's own, so their quirks are WordPress's.
pub trait UrlParsing {
    /// `parse_url( $url )`; `None` where PHP returns `false` (a URL it cannot parse).
    fn parse_url(&self, url: &str) -> Result<Option<UrlParts>, RewriteError>;
    /// `parse_str( $query, $result )`.
    fn parse_str(&self, query: &[u8]) -> Result<QueryVars, RewriteError>;
}

/// The Rewrite API other seams call. Each call reads the live rewrite object (in PHP, `$wp_rewrite` through PHP's
/// dispatch) when WordPress reads it.
pub trait Rewrite {
    /// `$wp_rewrite->using_permalinks()`.
    fn using_permalinks(&self) -> Result<bool, RewriteError>;
    /// `url_to_postid()`: the post ID a URL resolves to, or 0. The implementation loads the state it needs.
    fn url_to_postid(&self, url: &str) -> Result<u64, RewriteError>;
}
