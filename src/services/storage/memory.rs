use std::sync::Mutex;

use async_trait::async_trait;

use super::{StorageBackend, StorageError};

#[derive(Default)]
struct Inner {
    errors: Vec<crate::error_surface::ErrorRecord>,
    crashes: Vec<crate::services::crash_report::CrashReport>,
    uploaded: Vec<String>,
}

pub struct MemoryStorage {
    inner: Mutex<Inner>,
}

impl MemoryStorage {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(Inner::default()),
        }
    }
}

fn lock_err() -> StorageError {
    StorageError::Decode("in-memory storage lock poisoned".to_string())
}

// why: async_trait emits #[must_use] wrappers that nightly clippy flags as double_must_use.
#[allow(clippy::double_must_use)]
#[async_trait]
impl StorageBackend for MemoryStorage {
    async fn schema_version(&self) -> Result<i64, StorageError> {
        Ok(0)
    }
    async fn health_check(&self) -> Result<(), StorageError> {
        Ok(())
    }
    async fn maintenance(&self) -> Result<(), StorageError> {
        Ok(())
    }
    async fn persist_error_record(
        &self,
        record: &crate::error_surface::ErrorRecord,
    ) -> Result<(), StorageError> {
        let mut inner = self.inner.lock().map_err(|_| lock_err())?;
        if inner.errors.iter().any(|r| r.id == record.id) {
            return Ok(());
        }
        inner.errors.push(record.clone());
        Ok(())
    }
    async fn load_error_history(
        &self,
        limit: usize,
    ) -> Result<Vec<crate::error_surface::ErrorRecord>, StorageError> {
        let inner = self.inner.lock().map_err(|_| lock_err())?;
        Ok(inner.errors.iter().rev().take(limit).cloned().collect())
    }
    async fn persist_crash_report(
        &self,
        report: &crate::services::crash_report::CrashReport,
    ) -> Result<(), StorageError> {
        let mut inner = self.inner.lock().map_err(|_| lock_err())?;
        if inner.crashes.iter().any(|r| r.id == report.id) {
            return Ok(());
        }
        inner.crashes.push(report.clone());
        Ok(())
    }
    async fn load_pending_crash_reports(
        &self,
        limit: usize,
    ) -> Result<Vec<crate::services::crash_report::CrashReport>, StorageError> {
        let inner = self.inner.lock().map_err(|_| lock_err())?;
        Ok(inner
            .crashes
            .iter()
            .filter(|r| !inner.uploaded.contains(&r.id))
            .take(limit)
            .cloned()
            .collect())
    }
    async fn mark_crash_report_uploaded(
        &self,
        id: &str,
        _uploaded_at: &str,
    ) -> Result<(), StorageError> {
        let mut inner = self.inner.lock().map_err(|_| lock_err())?;
        if !inner.uploaded.iter().any(|u| u == id) {
            inner.uploaded.push(id.to_string());
        }
        Ok(())
    }
}
