//! The three-way diff a replay reports for a held or merged entry.

use speedyspec_operation_contracts::Value;

use crate::JournalError;

fn invalid(field: &str) -> JournalError {
    JournalError::Invalid(format!("diff.{field}"))
}

fn lines(value: &Value, key: &str) -> Result<Vec<String>, JournalError> {
    match value.get(key) {
        Some(Value::List(items)) => items
            .iter()
            .map(|item| match item {
                Value::String(line) => Ok(line.clone()),
                _ => Err(invalid(key)),
            })
            .collect(),
        _ => Err(invalid(key)),
    }
}

/// The value under `key`, which must be present (a present null is a value).
fn present(value: &Value, key: &str) -> Result<Value, JournalError> {
    value.get(key).cloned().ok_or_else(|| invalid(key))
}

fn text_list(lines: &[String]) -> Value {
    Value::List(
        lines
            .iter()
            .map(|line| Value::from(line.as_str()))
            .collect(),
    )
}

/// One region of a long-text field the three versions disagree on, in lines.
#[derive(Clone, Debug, PartialEq)]
pub struct LineHunk {
    /// The zero-based line of the base text the hunk starts at.
    pub base_start: usize,
    /// The base text's lines in the hunk.
    pub base: Vec<String>,
    /// The current text's lines in the hunk.
    pub current: Vec<String>,
    /// The offline edit's lines in the hunk.
    pub offline: Vec<String>,
    /// The merged lines, when the merge could decide.
    pub merged: Option<Vec<String>>,
    /// Whether the merge could not decide this hunk.
    pub conflict: bool,
}

/// One field's base, current and offline values, and what the merge made of them.
#[derive(Clone, Debug, PartialEq)]
pub struct FieldDiff {
    /// The field's name.
    pub name: String,
    /// The value the client last saw.
    pub base: Value,
    /// The value now.
    pub current: Value,
    /// The value the offline edit set.
    pub offline: Value,
    /// The merged value, when the merge could decide.
    pub merged: Option<Value>,
    /// Whether the merge could not decide this field.
    pub conflict: bool,
    /// The line-level hunks, for long text only.
    pub hunks: Option<Vec<LineHunk>>,
}

impl LineHunk {
    fn to_value(&self) -> Value {
        let mut entries = vec![
            (
                "baseStart",
                Value::Int(i64::try_from(self.base_start).unwrap_or(i64::MAX)),
            ),
            ("base", text_list(&self.base)),
            ("current", text_list(&self.current)),
            ("offline", text_list(&self.offline)),
        ];
        if let Some(merged) = &self.merged {
            entries.push(("merged", text_list(merged)));
        }
        entries.push(("conflict", Value::Bool(self.conflict)));
        Value::map(entries)
    }

    fn from_value(value: &Value) -> Result<Self, JournalError> {
        Ok(LineHunk {
            base_start: match value.get("baseStart") {
                Some(Value::Int(n)) => usize::try_from(*n).map_err(|_| invalid("baseStart"))?,
                _ => return Err(invalid("baseStart")),
            },
            base: lines(value, "base")?,
            current: lines(value, "current")?,
            offline: lines(value, "offline")?,
            merged: match value.get("merged") {
                None | Some(Value::Null) => None,
                Some(_) => Some(lines(value, "merged")?),
            },
            conflict: matches!(value.get("conflict"), Some(Value::Bool(true))),
        })
    }
}

impl FieldDiff {
    /// The diff as JSON: `{ name, base, current, offline, merged?, conflict, hunks? }`.
    pub fn to_value(&self) -> Value {
        let mut entries = vec![
            ("name", Value::from(self.name.as_str())),
            ("base", self.base.clone()),
            ("current", self.current.clone()),
            ("offline", self.offline.clone()),
        ];
        if let Some(merged) = &self.merged {
            entries.push(("merged", merged.clone()));
        }
        entries.push(("conflict", Value::Bool(self.conflict)));
        if let Some(hunks) = &self.hunks {
            entries.push((
                "hunks",
                Value::List(hunks.iter().map(LineHunk::to_value).collect()),
            ));
        }
        Value::map(entries)
    }

    /// Reads a diff back from its JSON.
    pub fn from_value(value: &Value) -> Result<Self, JournalError> {
        if !matches!(value, Value::Map(_)) {
            return Err(invalid("entry"));
        }
        let name = match value.get("name") {
            Some(Value::String(name)) => name.clone(),
            _ => return Err(invalid("name")),
        };
        let hunks = match value.get("hunks") {
            None | Some(Value::Null) => None,
            Some(Value::List(items)) => Some(
                items
                    .iter()
                    .map(LineHunk::from_value)
                    .collect::<Result<_, _>>()?,
            ),
            Some(_) => return Err(invalid("hunks")),
        };
        Ok(FieldDiff {
            name,
            base: present(value, "base")?,
            current: present(value, "current")?,
            offline: present(value, "offline")?,
            merged: value.get("merged").cloned(),
            conflict: match value.get("conflict") {
                Some(Value::Bool(conflict)) => *conflict,
                _ => return Err(invalid("conflict")),
            },
            hunks,
        })
    }
}
