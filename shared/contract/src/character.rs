//! Character manifests and catalogs.
use crate::motion::ProviderIdentity;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CharacterManifest {
    /// Core-owned body contract file for this character.
    pub body: String,
    /// Animation provider that owns the rest of the package files.
    pub motion: ProviderRef,
}

/// A manifest reference: provider identity, package and optional config path.
#[derive(Debug, Clone, Deserialize)]
pub struct ProviderRef {
    #[serde(flatten)]
    pub identity: ProviderIdentity,
    /// Provider package directory, resolved from the repository root.
    pub package: String,
    /// Provider-private config path inside the package.
    #[serde(default)]
    pub config: Option<String>,
}

/// Character id -> manifest path.
pub type CharacterCatalog = BTreeMap<String, String>;
