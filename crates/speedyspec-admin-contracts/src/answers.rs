//! The answer builders: the reference's `wp_admin_{post,term,comment}_answer_builders` filters.

use speedyspec_operation_contracts::Value;

use crate::AdminError;

/// Which answer-builder filter a screen's builder comes through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnswerFamily {
    Post,
    Term,
    Comment,
}

impl AnswerFamily {
    /// The filter name: `wp_admin_{post|term|comment}_answer_builders`.
    pub fn filter(&self) -> &'static str {
        match self {
            Self::Post => "wp_admin_post_answer_builders",
            Self::Term => "wp_admin_term_answer_builders",
            Self::Comment => "wp_admin_comment_answer_builders",
        }
    }
}

/// One entry of a family's core map, e.g. `("edit-posts", "wp_admin_posts_list_answer")`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CoreBuilder {
    pub screen: &'static str,
    pub function: &'static str,
}

/// What a screen's builder produced.
#[derive(Clone, Debug, PartialEq)]
pub enum BuiltAnswer {
    /// The screen's builder is still the core function: the Rust builder named by it runs.
    Core(&'static str),
    /// A plugin's callable ran: `(array) call_user_func( $builder, $args )`.
    Plugin(Value),
}

/// Strategy per `screen`: the core builder runs in Rust, a plugin's builder is a PHP callable.
pub trait AnswerBuilders {
    /// Applies the family's filter to the core map, keeps `is_callable` entries, returns the screens in order.
    /// Used by `validate_screen` (the reference fires the filter during validation, defaults included).
    fn screens(
        &self,
        family: AnswerFamily,
        core: &[CoreBuilder],
    ) -> Result<Vec<String>, AdminError>;

    /// Applies the filter again and runs the builder for `screen`, falling back to `fallback` (the reference's
    /// `?? 'wp_admin_terms_list_answer'`) when the screen is missing.
    fn build(
        &self,
        family: AnswerFamily,
        core: &[CoreBuilder],
        screen: &str,
        fallback: &'static str,
        args: &Value,
    ) -> Result<BuiltAnswer, AdminError>;
}
