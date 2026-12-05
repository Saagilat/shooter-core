//! JSON loading, path resolution and config fingerprints.
use super::ConfigError;
use serde::de::DeserializeOwned;
use std::fs;
use std::path::{Path, PathBuf};

pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, ConfigError> {
    let text = fs::read_to_string(path).map_err(|source| ConfigError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    serde_json::from_str(&text).map_err(|source| ConfigError::Parse {
        path: path.to_path_buf(),
        source,
    })
}

pub fn resolve(root: &Path, relative: &str) -> PathBuf {
    root.join(relative)
}

/// Stable fingerprint of every file that changes simulation behavior.
///
/// The hash does not need to be cryptographic; it only has to identify the
/// exact config bytes used by a replay. File labels are hashed too, so moving a
/// value between files changes the fingerprint.
pub fn config_fingerprint(files: &[(String, PathBuf)]) -> Result<String, ConfigError> {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for (label, path) in files {
        let bytes = fs::read(path).map_err(|source| ConfigError::Read {
            path: path.clone(),
            source,
        })?;
        hash = fnv1a(hash, label.as_bytes());
        hash = fnv1a(hash, b"\0");
        hash = fnv1a(hash, &bytes);
        hash = fnv1a(hash, b"\0");
    }
    Ok(format!("{hash:016x}"))
}

/// Every file in a character package, sorted by relative path.
///
/// The package is the provider's namespace, so the replay hash covers all of
/// it instead of a hand-maintained file list.
pub fn package_files(dir: &Path) -> Result<Vec<(String, PathBuf)>, ConfigError> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) -> Result<(), ConfigError> {
        let entries = fs::read_dir(dir).map_err(|source| ConfigError::Read {
            path: dir.to_path_buf(),
            source,
        })?;
        for entry in entries {
            let entry = entry.map_err(|source| ConfigError::Read {
                path: dir.to_path_buf(),
                source,
            })?;
            let path = entry.path();
            if path.is_dir() {
                walk(base, &path, out)?;
            } else if path.is_file() {
                let relative = path
                    .strip_prefix(base)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push((relative, path));
            }
        }
        Ok(())
    }
    let mut files = Vec::new();
    walk(dir, dir, &mut files)?;
    files.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(files)
}

fn fnv1a(mut hash: u64, bytes: &[u8]) -> u64 {
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}
