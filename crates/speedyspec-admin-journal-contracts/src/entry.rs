//! Journal entries (Command: a serialized admin route call) and the results replaying them produces.

use std::collections::BTreeMap;

use speedyspec_admin_contracts::{AdminReply, RouteName};
use speedyspec_operation_contracts::Value;
use speedyspec_rest_contracts::RestMethod;

use crate::time::{canonical_uuid, format_rfc3339_ms, parse_rfc3339_ms};
use crate::{FieldDiff, JournalError};

fn invalid(field: &str) -> JournalError {
    JournalError::Invalid(field.to_owned())
}

/// A string-keyed map of `value` under `field`: `None` when absent or null, an error when not a map.
fn optional_map(
    value: &Value,
    key: &str,
    field: &str,
) -> Result<Option<BTreeMap<String, Value>>, JournalError> {
    match value.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Map(map)) => Ok(Some(
            map.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
        )),
        Some(_) => Err(invalid(field)),
    }
}

fn required_time(value: &Value, key: &str) -> Result<i64, JournalError> {
    match value.get(key) {
        Some(Value::String(text)) => parse_rfc3339_ms(text).ok_or_else(|| invalid(key)),
        _ => Err(invalid(key)),
    }
}

fn map_value(map: &BTreeMap<String, Value>) -> Value {
    Value::map(map.iter().map(|(k, v)| (k.clone(), v.clone())))
}

/// An entry's id: a UUID of any version, held in its canonical lower-case form.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntryId(String);

impl EntryId {
    /// `text` as an id; upper-case digits are lower-cased.
    pub fn parse(text: &str) -> Result<Self, JournalError> {
        canonical_uuid(text)
            .map(EntryId)
            .ok_or_else(|| invalid("id"))
    }

    /// The id as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// When a replayed entry is held for the user's review.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReviewMode {
    /// Only when the merge leaves conflicts (the default).
    #[default]
    Conflicts,
    /// Every entry with a `base` is held for review, even when the merge is clean.
    Always,
}

impl ReviewMode {
    fn as_str(self) -> &'static str {
        match self {
            ReviewMode::Conflicts => "conflicts",
            ReviewMode::Always => "always",
        }
    }
}

/// The route call an entry makes.
#[derive(Clone, Debug, PartialEq)]
pub struct EntryParams {
    /// The HTTP method; `None` takes the route's own.
    /// The HTTP method; `None` takes the route's own.
    pub method: Option<RestMethod>,
    /// The route's path parameters.
    pub path: BTreeMap<String, Value>,
    /// The route's query parameters.
    pub query: BTreeMap<String, Value>,
    /// Always a map.
    pub body: Value,
}

/// What the client last saw of the resource the entry edits.
#[derive(Clone, Debug, PartialEq)]
pub struct EntryBase {
    /// The resource name (`option:blogname`).
    /// The resource name (`option:blogname`).
    pub resource: String,
    /// The field values the client last saw.
    pub fields: BTreeMap<String, Value>,
}

/// One queued admin route call.
#[derive(Clone, Debug, PartialEq)]
pub struct JournalEntry {
    /// The entry's id; the idempotency key.
    pub id: EntryId,
    /// The admin route the entry calls.
    pub route: RouteName,
    /// The call's method and parameters.
    pub params: EntryParams,
    /// When the user made the edit, UTC milliseconds.
    pub created_at_ms: i64,
    /// The client's clock when it sent the entry, UTC milliseconds.
    pub client_now_ms: i64,
    /// What the client last saw of the resource, when it sent that.
    pub base: Option<EntryBase>,
    /// When the entry is held for review.
    pub review: ReviewMode,
}

impl JournalEntry {
    /// Parses an entry from its request JSON. Rejects, as `Invalid(<field>)`: a non-UUID `id`; a `route` that is not a
    /// [`RouteName`]; `createdAt` or `clientNow` missing or not RFC 3339 with an offset; `params.body` not a map;
    /// `params.method` not a method; `base.fields` not a map; `review` not `conflicts` or `always`.
    pub fn from_value(value: &Value) -> Result<Self, JournalError> {
        if !matches!(value, Value::Map(_)) {
            return Err(invalid("entry"));
        }
        let id = match value.get("id") {
            Some(Value::String(text)) => EntryId::parse(text)?,
            _ => return Err(invalid("id")),
        };
        let route = match value.get("route") {
            Some(Value::String(text)) => RouteName::new(text).map_err(|_| invalid("route"))?,
            _ => return Err(invalid("route")),
        };
        let params = match value.get("params") {
            None | Some(Value::Null) => EntryParams::default(),
            Some(params @ Value::Map(_)) => EntryParams::from_value(params)?,
            Some(_) => return Err(invalid("params")),
        };
        let base = match value.get("base") {
            None | Some(Value::Null) => None,
            Some(base @ Value::Map(_)) => Some(EntryBase::from_value(base)?),
            Some(_) => return Err(invalid("base")),
        };
        let review = match value.get("review") {
            None | Some(Value::Null) => ReviewMode::Conflicts,
            Some(Value::String(word)) if word == "conflicts" => ReviewMode::Conflicts,
            Some(Value::String(word)) if word == "always" => ReviewMode::Always,
            Some(_) => return Err(invalid("review")),
        };
        Ok(JournalEntry {
            id,
            route,
            params,
            created_at_ms: required_time(value, "createdAt")?,
            client_now_ms: required_time(value, "clientNow")?,
            base,
            review,
        })
    }

    /// The entry as JSON, times in UTC with milliseconds; [`from_value`](JournalEntry::from_value) reads it back.
    pub fn to_value(&self) -> Value {
        let mut entries = vec![
            ("id", Value::from(self.id.as_str())),
            ("route", Value::from(self.route.as_str())),
            ("params", self.params.to_value()),
            (
                "createdAt",
                Value::from(format_rfc3339_ms(self.created_at_ms)),
            ),
            (
                "clientNow",
                Value::from(format_rfc3339_ms(self.client_now_ms)),
            ),
            ("review", Value::from(self.review.as_str())),
        ];
        if let Some(base) = &self.base {
            entries.push(("base", base.to_value()));
        }
        Value::map(entries)
    }
}

impl Default for EntryParams {
    /// No method, no parameters and an empty map body.
    fn default() -> Self {
        EntryParams {
            method: None,
            path: BTreeMap::new(),
            query: BTreeMap::new(),
            body: Value::Map(Default::default()),
        }
    }
}

impl EntryParams {
    fn from_value(value: &Value) -> Result<Self, JournalError> {
        let method = match value.get("method") {
            None | Some(Value::Null) => None,
            Some(Value::String(name)) => {
                Some(RestMethod::parse(name).ok_or_else(|| invalid("params.method"))?)
            }
            Some(_) => return Err(invalid("params.method")),
        };
        let body = match value.get("body") {
            None | Some(Value::Null) => Value::Map(Default::default()),
            Some(body @ Value::Map(_)) => body.clone(),
            Some(_) => return Err(invalid("params.body")),
        };
        Ok(EntryParams {
            method,
            path: optional_map(value, "path", "params.path")?.unwrap_or_default(),
            query: optional_map(value, "query", "params.query")?.unwrap_or_default(),
            body,
        })
    }

    fn to_value(&self) -> Value {
        let mut entries = Vec::new();
        if let Some(method) = self.method {
            entries.push(("method", Value::from(method.as_str())));
        }
        entries.push(("path", map_value(&self.path)));
        entries.push(("query", map_value(&self.query)));
        entries.push(("body", self.body.clone()));
        Value::map(entries)
    }
}

impl EntryBase {
    fn from_value(value: &Value) -> Result<Self, JournalError> {
        let resource = match value.get("resource") {
            Some(Value::String(text)) => text.clone(),
            _ => return Err(invalid("base.resource")),
        };
        let fields =
            optional_map(value, "fields", "base.fields")?.ok_or_else(|| invalid("base.fields"))?;
        Ok(EntryBase { resource, fields })
    }

    fn to_value(&self) -> Value {
        Value::map([
            ("resource", Value::from(self.resource.as_str())),
            ("fields", map_value(&self.fields)),
        ])
    }
}

/// Where an entry stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryStatus {
    /// Claimed, running.
    Applying,
    /// Replayed as sent.
    Applied,
    /// Replayed with the offline edit merged into newer values.
    Merged,
    /// Already known: the stored result is returned.
    Duplicate,
    /// Held: the merge needs the user's decision.
    NeedsReview,
    /// Held: the journal cannot replay it yet.
    Refused,
    /// Replayed and the route failed; nothing saved.
    Failed,
    /// The user dropped it.
    Discarded,
}

impl EntryStatus {
    /// The status word stored and served (`needs-review`).
    pub fn as_str(&self) -> &'static str {
        match self {
            EntryStatus::Applying => "applying",
            EntryStatus::Applied => "applied",
            EntryStatus::Merged => "merged",
            EntryStatus::Duplicate => "duplicate",
            EntryStatus::NeedsReview => "needs-review",
            EntryStatus::Refused => "refused",
            EntryStatus::Failed => "failed",
            EntryStatus::Discarded => "discarded",
        }
    }

    /// The status a word names.
    pub fn parse(word: &str) -> Option<Self> {
        Some(match word {
            "applying" => EntryStatus::Applying,
            "applied" => EntryStatus::Applied,
            "merged" => EntryStatus::Merged,
            "duplicate" => EntryStatus::Duplicate,
            "needs-review" => EntryStatus::NeedsReview,
            "refused" => EntryStatus::Refused,
            "failed" => EntryStatus::Failed,
            "discarded" => EntryStatus::Discarded,
            _ => return None,
        })
    }

    /// Whether the entry waits for the user: `NeedsReview` or `Refused`.
    pub fn is_held(&self) -> bool {
        matches!(self, EntryStatus::NeedsReview | EntryStatus::Refused)
    }
}

/// The outcome of replaying one entry.
#[derive(Clone, Debug, PartialEq)]
pub struct EntryResult {
    /// The entry's id.
    pub id: EntryId,
    /// Where the entry stands.
    pub status: EntryStatus,
    /// The as-of time the entry was replayed at, UTC milliseconds.
    pub as_of_ms: i64,
    /// The replayed route's answer.
    pub result: Option<AdminReply>,
    /// The per-field diff, for a held or merged entry.
    pub diff: Option<Vec<FieldDiff>>,
    /// `{ code, message, data: { status, … } }`.
    pub error: Option<Value>,
}

impl EntryResult {
    /// The result as JSON: `{ id, status, asOf, result?, diff?, error? }`. An `Applying` entry is only ever seen
    /// by a second request, so it is served as `duplicate`.
    pub fn to_value(&self) -> Value {
        let status = match self.status {
            EntryStatus::Applying => EntryStatus::Duplicate,
            other => other,
        };
        let mut entries = vec![
            ("id", Value::from(self.id.as_str())),
            ("status", Value::from(status.as_str())),
            ("asOf", Value::from(format_rfc3339_ms(self.as_of_ms))),
        ];
        if let Some(reply) = &self.result {
            entries.push((
                "result",
                Value::map([
                    ("status", Value::Int(i64::from(reply.status))),
                    ("body", reply.body.clone()),
                ]),
            ));
        }
        if let Some(diff) = &self.diff {
            entries.push((
                "diff",
                Value::List(diff.iter().map(FieldDiff::to_value).collect()),
            ));
        }
        if let Some(error) = &self.error {
            entries.push(("error", error.clone()));
        }
        Value::map(entries)
    }

    /// Reads a result back from its JSON, as [`to_value`](EntryResult::to_value) wrote it. A `duplicate` status
    /// reads as [`EntryStatus::Duplicate`]: an `Applying` entry is served as one, so the two cannot be told apart.
    pub fn from_value(value: &Value) -> Result<Self, JournalError> {
        if !matches!(value, Value::Map(_)) {
            return Err(invalid("result"));
        }
        let id = match value.get("id") {
            Some(Value::String(text)) => EntryId::parse(text)?,
            _ => return Err(invalid("id")),
        };
        let status = match value.get("status") {
            Some(Value::String(word)) => {
                EntryStatus::parse(word).ok_or_else(|| invalid("status"))?
            }
            _ => return Err(invalid("status")),
        };
        let reply = match value.get("result") {
            None | Some(Value::Null) => None,
            Some(reply @ Value::Map(_)) => {
                let code = match reply.get("status") {
                    Some(Value::Int(n)) => {
                        u16::try_from(*n).map_err(|_| invalid("result.status"))?
                    }
                    _ => return Err(invalid("result.status")),
                };
                Some(AdminReply {
                    status: code,
                    body: reply.get("body").cloned().unwrap_or(Value::Null),
                    headers: Vec::new(),
                })
            }
            Some(_) => return Err(invalid("result")),
        };
        let diff = match value.get("diff") {
            None | Some(Value::Null) => None,
            Some(Value::List(items)) => Some(
                items
                    .iter()
                    .map(FieldDiff::from_value)
                    .collect::<Result<Vec<_>, _>>()?,
            ),
            Some(_) => return Err(invalid("diff")),
        };
        Ok(EntryResult {
            id,
            status,
            as_of_ms: required_time(value, "asOf")?,
            result: reply,
            diff,
            error: match value.get("error") {
                None | Some(Value::Null) => None,
                Some(error) => Some(error.clone()),
            },
        })
    }
}
