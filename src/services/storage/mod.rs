#[cfg(all(not(target_family = "wasm"), feature = "storage-sqlite"))]
mod backend;
#[cfg(all(not(target_family = "wasm"), not(feature = "storage-sqlite")))]
mod memory;
#[cfg(any(target_family = "wasm", test))]
pub(crate) mod protocol;
mod runtime;
#[cfg(target_family = "wasm")]
mod web;

#[cfg(all(test, feature = "storage-sqlite"))]
#[cfg(not(target_family = "wasm"))]
pub(crate) use backend::SqliteStorage;
pub use runtime::*;

use async_trait::async_trait;
use gpui_kit::Global;

#[derive(Clone, Debug, Default)]
pub struct StorageSnapshot {
    pub available: bool,
    pub db_path: String,
    pub schema_version: i64,
    pub healthy: bool,
    pub last_maintenance_at: Option<String>,
    pub last_migration_result: Option<String>,
    pub last_error: Option<String>,
}

impl Global for StorageSnapshot {}

#[derive(Debug)]
pub enum StorageError {
    #[cfg(all(not(target_family = "wasm"), feature = "storage-sqlite"))]
    Sqlite {
        op: &'static str,
        source: rusqlite::Error,
    },
    Decode(String),
    Web(String),
}

impl std::fmt::Display for StorageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            #[cfg(all(not(target_family = "wasm"), feature = "storage-sqlite"))]
            Self::Sqlite { op, source } => write!(f, "{op}: {source}"),
            Self::Decode(message) => write!(f, "decode failed: {message}"),
            Self::Web(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for StorageError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            #[cfg(all(not(target_family = "wasm"), feature = "storage-sqlite"))]
            Self::Sqlite { source, .. } => Some(source),
            Self::Decode(_) | Self::Web(_) => None,
        }
    }
}

#[cfg(all(not(target_family = "wasm"), feature = "storage-sqlite"))]
impl StorageError {
    pub(crate) fn sqlite(op: &'static str, source: rusqlite::Error) -> Self {
        Self::Sqlite { op, source }
    }
}

// why: async_trait emits #[must_use] wrappers that nightly clippy flags as double_must_use.
#[allow(clippy::double_must_use)]
#[async_trait]
pub trait StorageBackend: Send + Sync {
    async fn schema_version(&self) -> Result<i64, StorageError>;
    async fn health_check(&self) -> Result<(), StorageError>;
    async fn maintenance(&self) -> Result<(), StorageError>;
    async fn persist_error_record(
        &self,
        error: &crate::error_surface::ErrorRecord,
    ) -> Result<(), StorageError>;
    async fn load_error_history(
        &self,
        limit: usize,
    ) -> Result<Vec<crate::error_surface::ErrorRecord>, StorageError>;
    async fn persist_crash_report(
        &self,
        report: &crate::services::crash_report::CrashReport,
    ) -> Result<(), StorageError>;
    async fn load_pending_crash_reports(
        &self,
        limit: usize,
    ) -> Result<Vec<crate::services::crash_report::CrashReport>, StorageError>;
    async fn mark_crash_report_uploaded(
        &self,
        id: &str,
        uploaded_at: &str,
    ) -> Result<(), StorageError>;
}

#[cfg(all(test, feature = "storage-sqlite"))]
#[path = "../storage.test.rs"]
mod storage_test;
