//! Static hit-body schema supplied by the animation provider.
//!
//! The core never reads a character package. The provider returns the part
//! names, damage classes and targeting flags; the core validates every posed
//! part against this schema.
use serde::{Deserialize, Serialize};
use std::borrow::Borrow;
use std::collections::BTreeMap;
use std::ops::Deref;

/// Stable identity of one hit part inside a character's hit-body schema.
///
/// The same id is the map key in `HitBodySpec` and the name in a posed
/// `HitPart`, so a part cannot drift between schema and pose.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PartId(pub String);

impl PartId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for PartId {
    fn from(value: &str) -> Self {
        Self(value.to_string())
    }
}

impl From<String> for PartId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl Deref for PartId {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Borrow<str> for PartId {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for PartId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl PartialEq<str> for PartId {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

impl PartialEq<&str> for PartId {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HitPartSpec {
    pub damage_class: String,
    /// Whether visibility and targeting expose this part. A joint filler may be
    /// hittable while remaining non-targetable.
    pub targetable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct HitBodySpec {
    /// Hittable part id -> class and targeting flag. A head is an ordinary part.
    pub parts: BTreeMap<PartId, HitPartSpec>,
}

impl HitBodySpec {
    pub fn damage_class(&self, name: &str) -> &str {
        self.parts
            .get(name)
            .map(|part| part.damage_class.as_str())
            .unwrap_or("body")
    }

    pub fn targetable(&self, name: &str) -> bool {
        self.parts.get(name).is_some_and(|part| part.targetable)
    }
}
