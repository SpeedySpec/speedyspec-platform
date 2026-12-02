//! The origins a detached admin may be served from, and the admin base URL a request names.

use crate::AdminError;

fn default_port(scheme: &str) -> u16 {
    if scheme == "https" { 443 } else { 80 }
}

/// `scheme://authority` split into its parts, with `rest` (path, query, fragment) left as written.
struct Parsed<'a> {
    scheme: &'static str,
    host: String,
    port: Option<u16>,
    rest: &'a str,
}

impl Parsed<'_> {
    /// The origin: the port left out when it is the scheme's default.
    fn origin(&self) -> String {
        match self.port.filter(|p| *p != default_port(self.scheme)) {
            Some(port) => format!("{}://{}:{port}", self.scheme, self.host),
            None => format!("{}://{}", self.scheme, self.host),
        }
    }
}

fn host_ok(host: &str, wildcard: bool) -> bool {
    !host.is_empty()
        && host.split('.').all(|label| {
            (wildcard && label == "*")
                || (!label.is_empty()
                    && !label.starts_with('-')
                    && !label.ends_with('-')
                    && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
        })
}

fn parse_url(s: &str, wildcard: bool) -> Option<Parsed<'_>> {
    let (scheme, after) = if let Some(after) = strip_prefix_ci(s, "https://") {
        ("https", after)
    } else {
        ("http", strip_prefix_ci(s, "http://")?)
    };
    let end = after.find(['/', '?', '#']).unwrap_or(after.len());
    let (authority, rest) = after.split_at(end);
    let (host, port) = match authority.split_once(':') {
        Some((host, port)) => {
            if port.is_empty() || !port.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            (host, Some(port.parse::<u16>().ok()?))
        }
        None => (authority, None),
    };
    let host = host.to_ascii_lowercase();
    host_ok(&host, wildcard).then_some(Parsed {
        scheme,
        host,
        port,
        rest,
    })
}

fn strip_prefix_ci<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    s.get(..prefix.len())
        .filter(|head| head.eq_ignore_ascii_case(prefix))
        .map(|_| &s[prefix.len()..])
}

/// One allowed origin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OriginPattern {
    /// `scheme://host[:port]`, written the way [`OriginPattern::parse`] normalises it: lower case, the scheme's
    /// default port left out.
    Exact(String),
    /// `scheme://prefix*.suffix[:port]`: exactly one extra label stands where the `*` is.
    Subdomain {
        scheme: String,
        /// The labels before the `*`, each with its trailing dot (`admin.`); empty when `*` is the first label.
        prefix: String,
        /// The labels after the `*`, without the dot (`example`).
        suffix: String,
        port: Option<u16>,
    },
}

impl OriginPattern {
    /// `scheme://host[:port]`, or `scheme://…*…` with exactly one `*` standing as a whole label and a host after
    /// it. `*` alone, a path, no scheme or a `*` inside a label is `Err(InvalidOrigin)`.
    pub fn parse(s: &str) -> Result<Self, AdminError> {
        let bad = || AdminError::InvalidOrigin(s.to_owned());
        let parsed = parse_url(s, true).ok_or_else(bad)?;
        if !parsed.rest.is_empty() {
            return Err(bad());
        }
        let labels: Vec<&str> = parsed.host.split('.').collect();
        match labels.iter().filter(|l| l.contains('*')).count() {
            0 => Ok(OriginPattern::Exact(parsed.origin())),
            1 => {
                let at = labels.iter().position(|l| *l == "*").ok_or_else(bad)?;
                if at + 1 >= labels.len() {
                    return Err(bad());
                }
                Ok(OriginPattern::Subdomain {
                    scheme: parsed.scheme.to_owned(),
                    prefix: labels[..at].iter().map(|l| format!("{l}.")).collect(),
                    suffix: labels[at + 1..].join("."),
                    port: parsed.port,
                })
            }
            _ => Err(bad()),
        }
    }

    /// Whether `origin` (`scheme://host[:port]`, no path) is this pattern's. Hosts compare case-insensitively and an
    /// explicit default port equals none.
    pub fn matches(&self, origin: &str) -> bool {
        let Some(given) = parse_url(origin, false) else {
            return false;
        };
        if !given.rest.is_empty() {
            return false;
        }
        match self {
            OriginPattern::Exact(exact) => *exact == given.origin(),
            OriginPattern::Subdomain {
                scheme,
                prefix,
                suffix,
                port,
            } => {
                if given.scheme != scheme
                    || port.unwrap_or(default_port(scheme))
                        != given.port.unwrap_or(default_port(scheme))
                {
                    return false;
                }
                given
                    .host
                    .strip_prefix(prefix.as_str())
                    .and_then(|rest| rest.strip_suffix(suffix.as_str()))
                    .and_then(|rest| rest.strip_suffix('.'))
                    .is_some_and(|label| !label.is_empty() && !label.contains('.'))
            }
        }
    }
}

/// The origins a detached admin may be served from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AdminOrigins(Vec<OriginPattern>);

impl AdminOrigins {
    /// Patterns separated by commas or whitespace; an empty list allows nothing.
    pub fn parse_list(list: &str) -> Result<Self, AdminError> {
        list.split(|c: char| c == ',' || c.is_whitespace())
            .filter(|part| !part.is_empty())
            .map(OriginPattern::parse)
            .collect::<Result<Vec<_>, _>>()
            .map(AdminOrigins)
    }

    /// Whether any pattern matches `origin`.
    pub fn allows(&self, origin: &str) -> bool {
        self.0.iter().any(|pattern| pattern.matches(origin))
    }
}

/// The detached admin's base URL a request names (`X-SS-Admin-Base`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdminBase {
    /// Absolute http(s), no userinfo, query or fragment, ending with `/`.
    pub url: String,
}

impl AdminBase {
    /// The base URL `value` names, when it is a plain http(s) URL (no userinfo, query, fragment, whitespace or
    /// backslash) on an allowed origin. A missing trailing `/` is added.
    pub fn from_header(value: &str, origins: &AdminOrigins) -> Option<Self> {
        if value
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || c == '\\')
        {
            return None;
        }
        let parsed = parse_url(value, false)?;
        if parsed.rest.contains(['?', '#'])
            || (!parsed.rest.is_empty() && !parsed.rest.starts_with('/'))
        {
            return None;
        }
        if !origins.allows(&parsed.origin()) {
            return None;
        }
        let url = if value.ends_with('/') {
            value.to_owned()
        } else {
            format!("{value}/")
        };
        Some(AdminBase { url })
    }

    /// The URL's origin, `scheme://host[:port]`.
    pub fn origin(&self) -> String {
        parse_url(&self.url, false).map_or_else(String::new, |p| p.origin())
    }
}
