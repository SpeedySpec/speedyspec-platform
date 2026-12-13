//! The HTML API's small value classes.

/// `WP_HTML_Span`: a byte range of the document, where a bookmark points.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Span {
    /// Byte offset where the span starts.
    pub start: usize,
    /// Byte length of the span.
    pub length: usize,
}

impl Span {
    /// `new WP_HTML_Span( $start, $length )`.
    pub const fn new(start: usize, length: usize) -> Self {
        Span { start, length }
    }
}

/// `WP_HTML_Text_Replacement`: replace `length` bytes at `start` with `text` when the updates are applied.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct TextReplacement {
    /// Byte offset where the replaced text starts.
    pub start: usize,
    /// Byte length of the replaced text.
    pub length: usize,
    /// The new text.
    pub text: Vec<u8>,
}

impl TextReplacement {
    /// `new WP_HTML_Text_Replacement( $start, $length, $text )`.
    pub fn new(start: usize, length: usize, text: impl Into<Vec<u8>>) -> Self {
        TextReplacement {
            start,
            length,
            text: text.into(),
        }
    }
}

/// `WP_HTML_Attribute_Token`: where one attribute of a start tag sits.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct AttributeToken {
    /// The attribute's name, as written.
    pub name: Vec<u8>,
    /// Byte offset of the raw value.
    pub value_starts_at: usize,
    /// Byte length of the raw value.
    pub value_length: usize,
    /// Byte offset of the whole attribute.
    pub start: usize,
    /// Byte length of the whole attribute.
    pub length: usize,
    /// Whether the attribute has no value (`<input disabled>`).
    pub is_true: bool,
}

/// The namespace an element or token is in: `WP_HTML_Token::$namespace` and the Tag Processor's parsing namespace.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Namespace {
    /// `'html'`.
    #[default]
    Html,
    /// `'svg'`.
    Svg,
    /// `'math'`.
    Math,
}

impl Namespace {
    /// The name WordPress uses: `'html'`, `'svg'` or `'math'`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Namespace::Html => "html",
            Namespace::Svg => "svg",
            Namespace::Math => "math",
        }
    }

    /// The namespace WordPress names `name`; `None` for any other name.
    pub fn from_name(name: &[u8]) -> Option<Self> {
        match name {
            b"html" => Some(Namespace::Html),
            b"svg" => Some(Namespace::Svg),
            b"math" => Some(Namespace::Math),
            _ => None,
        }
    }
}

/// `WP_HTML_Token`: a node the HTML Processor has seen, without its `$on_destroy` callback, which belongs to the
/// binding that owns the bookmark.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Token {
    /// The bookmark holding the token's place in the document, if any.
    pub bookmark_name: Option<Vec<u8>>,
    /// The node's name: a tag name, or `#text`, `#comment` and the like.
    pub node_name: Vec<u8>,
    /// Whether the tag carried a self-closing flag.
    pub has_self_closing_flag: bool,
    /// The namespace the node is in.
    pub namespace: Namespace,
    /// `'math'` or `'html'` when the node is a MathML or HTML integration point (`$integration_node_type`).
    pub integration_node_type: Option<Namespace>,
}

/// `WP_HTML_Stack_Event::PUSH` or `::POP`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StackOperation {
    /// `'push'`.
    Push,
    /// `'pop'`.
    Pop,
}

impl StackOperation {
    /// `'push'` or `'pop'`.
    pub const fn as_str(self) -> &'static str {
        match self {
            StackOperation::Push => "push",
            StackOperation::Pop => "pop",
        }
    }
}

/// `WP_HTML_Stack_Event`: a token pushed onto or popped off the stack of open elements.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct StackEvent<T = Token> {
    /// The token.
    pub token: T,
    /// Push or pop.
    pub operation: StackOperation,
    /// `'virtual'` when the parser made the token up, `'real'` when the document has it.
    pub provenance: Vec<u8>,
}
