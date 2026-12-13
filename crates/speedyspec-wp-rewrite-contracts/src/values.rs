use speedyspec_routing::{Endpoint, Permastruct, QueryVars, RewriteTag, Rule};

/// `WP_Rewrite`'s public properties, with WordPress's names and defaults.
///
/// The cached structures are `None` while unset (PHP's `unset()`), so the getters can tell "not computed yet" from
/// "computed as empty", as WordPress does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RewriteState {
    /// `permalink_structure`, as `WP_Rewrite` holds it.
    pub permalink_structure: String,
    /// `use_trailing_slashes`, as `WP_Rewrite` holds it.
    pub use_trailing_slashes: bool,
    /// `author_base`, as `WP_Rewrite` holds it.
    pub author_base: String,
    /// `author_structure`, as `WP_Rewrite` holds it.
    pub author_structure: Option<String>,
    /// `date_structure`, as `WP_Rewrite` holds it.
    pub date_structure: Option<String>,
    /// `page_structure`, as `WP_Rewrite` holds it.
    pub page_structure: Option<String>,
    /// `search_base`, as `WP_Rewrite` holds it.
    pub search_base: String,
    /// `search_structure`, as `WP_Rewrite` holds it.
    pub search_structure: Option<String>,
    /// `comments_base`, as `WP_Rewrite` holds it.
    pub comments_base: String,
    /// `pagination_base`, as `WP_Rewrite` holds it.
    pub pagination_base: String,
    /// `comments_pagination_base`, as `WP_Rewrite` holds it.
    pub comments_pagination_base: String,
    /// `feed_base`, as `WP_Rewrite` holds it.
    pub feed_base: String,
    /// `comment_feed_structure`, as `WP_Rewrite` holds it.
    pub comment_feed_structure: Option<String>,
    /// `feed_structure`, as `WP_Rewrite` holds it.
    pub feed_structure: Option<String>,
    /// `front`, as `WP_Rewrite` holds it.
    pub front: String,
    /// `root`, as `WP_Rewrite` holds it.
    pub root: String,
    /// `index`, as `WP_Rewrite` holds it.
    pub index: String,
    /// `matches`, as `WP_Rewrite` holds it.
    pub matches: String,
    /// `rules`, as `WP_Rewrite` holds it.
    pub rules: Option<Vec<Rule>>,
    /// `extra_rules`, as `WP_Rewrite` holds it.
    pub extra_rules: Vec<Rule>,
    /// `extra_rules_top`, as `WP_Rewrite` holds it.
    pub extra_rules_top: Vec<Rule>,
    /// `non_wp_rules`, as `WP_Rewrite` holds it.
    pub non_wp_rules: Vec<Rule>,
    /// `extra_permastructs`, as `WP_Rewrite` holds it.
    pub extra_permastructs: Vec<(String, Permastruct)>,
    /// `endpoints`, as `WP_Rewrite` holds it.
    pub endpoints: Vec<Endpoint>,
    /// `use_verbose_rules`, as `WP_Rewrite` holds it.
    pub use_verbose_rules: bool,
    /// `use_verbose_page_rules`, as `WP_Rewrite` holds it.
    pub use_verbose_page_rules: bool,
    /// `rewritecode`, `rewritereplace` and `queryreplace`, as one list in their order.
    pub tags: Vec<RewriteTag>,
    /// `feeds`, as `WP_Rewrite` holds it.
    pub feeds: Vec<String>,
    /// The custom random content base, from the `wp_random_base` option; empty for the translated default.
    pub random_base: String,
}

fn tag(tag: &str, regex: &str, query: &str) -> RewriteTag {
    RewriteTag {
        tag: tag.into(),
        regex: regex.into(),
        query: query.into(),
    }
}

impl Default for RewriteState {
    fn default() -> RewriteState {
        RewriteState {
            permalink_structure: String::new(),
            use_trailing_slashes: false,
            author_base: "author".into(),
            author_structure: None,
            date_structure: None,
            page_structure: None,
            search_base: "search".into(),
            search_structure: None,
            comments_base: "comments".into(),
            pagination_base: "page".into(),
            comments_pagination_base: "comment-page".into(),
            feed_base: "feed".into(),
            comment_feed_structure: None,
            feed_structure: None,
            front: String::new(),
            root: String::new(),
            index: "index.php".into(),
            matches: String::new(),
            rules: None,
            extra_rules: Vec::new(),
            extra_rules_top: Vec::new(),
            non_wp_rules: Vec::new(),
            extra_permastructs: Vec::new(),
            endpoints: Vec::new(),
            use_verbose_rules: false,
            use_verbose_page_rules: true,
            tags: vec![
                tag("%year%", "([0-9]{4})", "year="),
                tag("%monthnum%", "([0-9]{1,2})", "monthnum="),
                tag("%day%", "([0-9]{1,2})", "day="),
                tag("%hour%", "([0-9]{1,2})", "hour="),
                tag("%minute%", "([0-9]{1,2})", "minute="),
                tag("%second%", "([0-9]{1,2})", "second="),
                tag("%postname%", "([^/]+)", "name="),
                tag("%post_id%", "([0-9]+)", "p="),
                tag("%author%", "([^/]+)", "author_name="),
                tag("%pagename%", "([^/]+?)", "pagename="),
                tag("%search%", "(.+)", "s="),
            ],
            feeds: ["feed", "rdf", "rss", "rss2", "atom"]
                .map(String::from)
                .to_vec(),
            random_base: String::new(),
        }
    }
}

/// URIs with their post IDs, in WordPress's order.
pub type UriIndex = Vec<(String, String)>;

/// A post type registered as `randomable`, as `WP_Rewrite::random_rewrite_rules()` reads it from
/// `get_post_types( array( 'randomable' => true ), 'objects' )`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RandomablePostType {
    /// The post type's name.
    pub name: String,
    /// `has_archive` when it is a string.
    pub archive_slug: Option<String>,
    /// Whether `rewrite` is an array: a post type without one has no pretty permalinks.
    pub rewrites: bool,
    /// `rewrite['slug']` when `rewrite` is an array holding a string slug.
    pub rewrite_slug: Option<String>,
}

/// A page or attachment as hierarchy reads need it: `ID`, `post_name` and `post_parent`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PageRow {
    /// `ID`.
    pub id: u64,
    /// `post_name`.
    pub name: String,
    /// `post_parent`; 0 for none.
    pub parent: u64,
}

/// The post a path resolves to: the `WP_Post` fields rewriting reads.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PostRef {
    /// `ID`.
    pub id: u64,
    /// `post_status`.
    pub post_status: String,
    /// `post_type`.
    pub post_type: String,
    /// `post_name`.
    pub post_name: String,
    /// `post_date`, as stored (`Y-m-d H:i:s`).
    pub post_date: String,
    /// `post_content` (`wp_resolve_numeric_slug_conflicts()` counts its `<!--nextpage-->` markers).
    pub post_content: String,
}

/// The query variables `url_to_postid()` hands `new WP_Query()`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PostQuery {
    /// The variables, in PHP's order.
    pub vars: QueryVars,
    /// True when `page` holds the integer `wp_resolve_numeric_slug_conflicts()` set (its text is that integer's
    /// digits), rather than a string from the URL.
    pub page_is_int: bool,
}

/// The flags of a post status object that rewriting reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PostStatusFlags {
    /// `public`.
    pub public: bool,
    /// `protected`.
    pub protected: bool,
    /// `private`.
    pub private: bool,
    /// `exclude_from_search`.
    pub exclude_from_search: bool,
}

/// A publicly queryable taxonomy, as `WP_Rewrite::random_rewrite_rules()` reads it from
/// `get_taxonomies( array( 'publicly_queryable' => true ), 'objects' )`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct QueryableTaxonomy {
    /// The taxonomy's name.
    pub name: String,
    /// `rewrite['slug']` when `rewrite` is an array holding a string slug.
    pub rewrite_slug: Option<String>,
    /// `object_type`: the post types it is registered for.
    pub object_types: Vec<String>,
}

/// `preg_match()`'s three answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PregMatch {
    /// `1`, with `$matches` (index 0 is the whole match). PHP leaves out trailing groups that did not take part.
    Matched(Vec<Option<Vec<u8>>>),
    /// `0`.
    NoMatch,
    /// `false`: the pattern is not valid PCRE (PHP has warned).
    Failed,
}

/// What `parse_url()` gives for a URL: the components `url_to_postid()` reads.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UrlParts {
    /// `scheme`.
    pub scheme: Option<String>,
    /// `host`.
    pub host: Option<String>,
    /// `path`.
    pub path: Option<String>,
}
