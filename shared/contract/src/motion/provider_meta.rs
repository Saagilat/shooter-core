//! Provider identity, factory and compatibility metadata.
use super::body::BodyDimensions;
use super::provider::MotionProvider;
use crate::POSE_VERSION;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

pub const PROVIDER_PROTOCOL_VERSION: u32 = 1;

/// Identity of a concrete motion provider.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProviderIdentity {
    #[serde(alias = "provider")]
    pub id: String,
    pub version: u32,
}

/// Everything a provider may inspect while creating itself.
pub struct ProviderRequest<'a> {
    pub character: String,
    pub package_dir: &'a Path,
    /// Provider-private config path from `character.json.motion.config`,
    /// resolved inside `package_dir`.
    pub config: Option<&'a Path>,
    /// Read-only collision capsule from the core-owned body contract.
    pub body: BodyDimensions,
}

pub trait MotionProviderFactory: Send + Sync {
    fn id(&self) -> &'static str;
    fn version(&self) -> u32;
    fn create(&self, request: &ProviderRequest<'_>) -> Result<Box<dyn MotionProvider>, String>;
}

/// Everything a client needs to prove it can decode a provider's state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderCompatibility {
    pub protocol_version: u32,
    pub pose_version: u32,
    pub content_hash: String,
    pub providers: BTreeMap<String, ProviderIdentity>,
}

impl ProviderCompatibility {
    pub fn check(&self, other: &Self) -> Result<(), String> {
        if self.protocol_version != other.protocol_version {
            return Err(format!(
                "provider protocol {} != {}",
                self.protocol_version, other.protocol_version
            ));
        }
        if self.pose_version != other.pose_version || self.pose_version != POSE_VERSION {
            return Err(format!(
                "pose version {} != {} (expected {})",
                self.pose_version, other.pose_version, POSE_VERSION
            ));
        }
        if self.content_hash != other.content_hash {
            return Err(format!(
                "content hash {} != {}",
                self.content_hash, other.content_hash
            ));
        }
        if self.providers != other.providers {
            return Err(
                "provider identity differs; update the client or clear the cache".to_string(),
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compatibility() -> ProviderCompatibility {
        ProviderCompatibility {
            protocol_version: PROVIDER_PROTOCOL_VERSION,
            pose_version: POSE_VERSION,
            content_hash: "abc".to_string(),
            providers: BTreeMap::from([(
                "humanoid".to_string(),
                ProviderIdentity {
                    id: "placeholder".to_string(),
                    version: 1,
                },
            )]),
        }
    }

    #[test]
    fn matching_compatibility_passes() {
        let left = compatibility();
        assert!(left.check(&compatibility()).is_ok());
    }

    #[test]
    fn provider_version_mismatch_fails() {
        let left = compatibility();
        let mut right = compatibility();
        right
            .providers
            .get_mut("humanoid")
            .expect("provider")
            .version = 2;
        assert!(left.check(&right).is_err());
    }
}
