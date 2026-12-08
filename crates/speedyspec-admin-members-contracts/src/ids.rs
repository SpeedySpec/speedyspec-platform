//! Member and installation identifiers.

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use uuid::Uuid;

use crate::MembersError;

/// A member's id on its hub: an integer from 1, written without sign, padding or spaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MemberId(u64);

impl MemberId {
    /// A member id from a number; zero is refused.
    pub fn new(n: u64) -> Result<Self, MembersError> {
        if n == 0 {
            return Err(MembersError::InvalidId(n.to_string()));
        }
        Ok(Self(n))
    }

    /// A member id from `[1-9][0-9]*` in ASCII digits that fits a `u64`.
    pub fn parse(s: &str) -> Result<Self, MembersError> {
        let bytes = s.as_bytes();
        let canonical =
            !bytes.is_empty() && bytes[0] != b'0' && bytes.iter().all(u8::is_ascii_digit);
        let n = if canonical {
            s.parse::<u64>().ok()
        } else {
            None
        };
        n.map(Self)
            .ok_or_else(|| MembersError::InvalidId(s.chars().take(24).collect()))
    }

    /// The number.
    pub fn get(self) -> u64 {
        self.0
    }
}

impl fmt::Display for MemberId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Serialize for MemberId {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_u64(self.0)
    }
}

impl<'de> Deserialize<'de> for MemberId {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let n = u64::deserialize(d)?;
        Self::new(n).map_err(serde::de::Error::custom)
    }
}

/// An installation's identity: a lowercase, hyphenated, 36-character UUID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct InstallationId(Uuid);

impl InstallationId {
    /// Parses the one accepted form; upper case, braces, URNs and un-hyphenated forms are refused.
    pub fn parse(s: &str) -> Result<Self, MembersError> {
        let shaped = s.len() == 36
            && s.bytes().enumerate().all(|(i, b)| match i {
                8 | 13 | 18 | 23 => b == b'-',
                _ => b.is_ascii_digit() || (b'a'..=b'f').contains(&b),
            });
        let parsed = if shaped {
            Uuid::parse_str(s).ok()
        } else {
            None
        };
        parsed
            .map(Self)
            .ok_or_else(|| MembersError::InvalidInstallation(s.chars().take(40).collect()))
    }

    /// The canonical text.
    pub fn as_str(&self) -> String {
        self.0.hyphenated().to_string()
    }
}

impl fmt::Display for InstallationId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0.hyphenated(), f)
    }
}

impl Serialize for InstallationId {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.as_str())
    }
}

impl<'de> Deserialize<'de> for InstallationId {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Self::parse(&s).map_err(serde::de::Error::custom)
    }
}
