use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::{GenError, GenResult};

pub const SCHEMA_VERSION: u32 = 1;
pub const GENERATOR_VERSION: &str = "0.1.0";
pub const STATE_FILE: &str = ".gpui-starter.json";
pub const JOURNAL_FILE: &str = ".gpui-starter.journal.json";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct FileEntry {
    pub sha256: String,
    pub owner: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ProjectState {
    pub schema: u32,
    pub generator_version: String,
    pub name: String,
    pub slug: String,
    pub crate_name: String,
    pub app_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    pub preset: String,
    pub requested_modules: Vec<String>,
    pub resolved_modules: Vec<String>,
    pub files: BTreeMap<String, FileEntry>,
    pub migration_tombstones: Vec<String>,
}

pub fn normalize_for_hash(bytes: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'\r' {
            out.push(b'\n');
            if i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
                i += 1;
            }
        } else {
            out.push(bytes[i]);
        }
        i += 1;
    }
    out
}

pub fn hash_bytes(bytes: &[u8]) -> String {
    let normalized = normalize_for_hash(bytes);
    let digest = Sha256::digest(&normalized);
    let mut hex = String::with_capacity(64);
    for byte in digest {
        hex.push_str(&format!("{:02x}", byte));
    }
    hex
}

pub fn state_path(project_dir: &Path) -> PathBuf {
    project_dir.join(STATE_FILE)
}

impl ProjectState {
    pub fn load(project_dir: &Path) -> GenResult<Self> {
        let path = state_path(project_dir);
        let bytes = std::fs::read(&path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                GenError::usage(format!(
                    "no generator state at {} (not a generated project)",
                    path.display()
                ))
            } else {
                GenError::io(format!("read {}: {e}", path.display()))
            }
        })?;
        let state: ProjectState = serde_json::from_slice(&bytes)
            .map_err(|e| GenError::usage(format!("parse {}: {e}", path.display())))?;
        if state.schema != SCHEMA_VERSION {
            return Err(GenError::usage(format!(
                "unsupported state schema {}",
                state.schema
            )));
        }
        Ok(state)
    }

    pub fn to_bytes(&self) -> GenResult<Vec<u8>> {
        let mut text = serde_json::to_string_pretty(self)?;
        text.push('\n');
        Ok(text.into_bytes())
    }

    pub fn verify_paths(&self, project_dir: &Path, paths: &[String]) -> Vec<String> {
        let mut problems: Vec<String> = Vec::new();
        for path in paths {
            let Some(entry) = self.files.get(path) else {
                continue;
            };
            let full = project_dir.join(path);
            let metadata = match std::fs::symlink_metadata(&full) {
                Ok(m) => m,
                Err(_) => {
                    problems.push(format!("missing {path}"));
                    continue;
                }
            };
            if metadata.file_type().is_symlink() {
                problems.push(format!("symlink {path}"));
                continue;
            }
            if !metadata.is_file() {
                problems.push(format!("not a file {path}"));
                continue;
            }
            match std::fs::read(&full) {
                Ok(bytes) => {
                    if hash_bytes(&bytes) != entry.sha256 {
                        problems.push(format!("modified {path}"));
                    }
                }
                Err(e) => problems.push(format!("unreadable {path}: {e}")),
            }
        }
        problems
    }

    pub fn find_mismatches(&self, project_dir: &Path) -> Vec<String> {
        let paths: Vec<String> = self.files.keys().cloned().collect();
        self.verify_paths(project_dir, &paths)
    }
}
