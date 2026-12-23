use std::sync::Arc;

use gpui_kit::{App, BorrowAppContext as _, Global};

use super::{StorageBackend, StorageSnapshot};

#[cfg(all(not(target_family = "wasm"), feature = "storage-sqlite"))]
use super::StorageError;

#[cfg(all(not(target_family = "wasm"), feature = "storage-sqlite"))]
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct StorageRuntime {
    pub(crate) backend: Arc<dyn StorageBackend>,
}

impl Global for StorageRuntime {}

#[cfg(all(not(target_family = "wasm"), feature = "storage-sqlite"))]
pub fn initialize(cx: &mut App) {
    use super::backend::SqliteStorage;

    let path = db_path(cx);
    let snapshot = StorageSnapshot {
        db_path: path.display().to_string(),
        last_migration_result: Some("migrations starting".to_string()),
        ..StorageSnapshot::default()
    };

    set_capabilities(true, &snapshot, cx);
    cx.set_global(snapshot);

    let bg = cx.background_executor().clone();
    cx.spawn(async move |cx| {
        let result = bg.spawn(async move { init_db(&path) }).await;
        match result {
            Ok((conn, schema_version)) => {
                let backend = Arc::new(SqliteStorage::new(conn)) as Arc<dyn StorageBackend>;
                let health_backend = Arc::clone(&backend);
                let health = bg
                    .spawn(async move { health_backend.health_check().await })
                    .await;
                let _ = cx.update(|cx| {
                    cx.set_global(StorageRuntime { backend });
                    let updated = cx.update_global::<StorageSnapshot, _>(|snap, _cx| {
                        snap.available = true;
                        snap.schema_version = schema_version;
                        snap.last_migration_result =
                            Some(format!("schema version {schema_version} ready"));
                        record_health_result(snap, health);
                        snap.clone()
                    });
                    set_capabilities(true, &updated, cx);
                    tracing::info!(
                        target: "gpui_starter::storage",
                        db_path = %updated.db_path,
                        schema_version,
                        "storage initialized"
                    );
                });
            }
            Err(err) => {
                let error = err.to_string();
                let _ = cx.update(|cx| {
                    let updated = cx.update_global::<StorageSnapshot, _>(|snap, _cx| {
                        snap.last_error = Some(error.clone());
                        snap.last_migration_result = Some("migration failed".to_string());
                        snap.clone()
                    });
                    set_capabilities(true, &updated, cx);
                    crate::lifecycle::set_startup_error(format!("migration failed: {error}"), cx);
                    tracing::error!(
                        target: "gpui_starter::storage",
                        db_path = %updated.db_path,
                        error = %error,
                        "storage initialization failed"
                    );
                });
            }
        }
    })
    .detach();
}

#[cfg(all(not(target_family = "wasm"), not(feature = "storage-sqlite")))]
pub fn initialize(cx: &mut App) {
    let snapshot = StorageSnapshot {
        db_path: ":memory: (lean, no sqlite)".to_string(),
        available: true,
        healthy: true,
        last_migration_result: Some("in-memory storage (lean)".to_string()),
        ..StorageSnapshot::default()
    };
    set_capabilities(true, &snapshot, cx);
    cx.set_global(snapshot);
    cx.set_global(StorageRuntime {
        backend: Arc::new(super::memory::MemoryStorage::new()),
    });
}

#[cfg(target_family = "wasm")]
pub fn initialize(cx: &mut App) {
    let boot = super::web::boot_storage_worker();

    let (initial, runtime) = match boot {
        Ok(backend) => {
            tracing::info!(
                target: "gpui_starter::storage",
                "storage worker spawned, initializing opfs sqlite"
            );
            let initial = StorageSnapshot {
                db_path: super::web::DB_PATH_LABEL.to_string(),
                last_migration_result: Some("sqlite worker starting".to_string()),
                ..StorageSnapshot::default()
            };
            (initial, Some(Arc::new(backend) as Arc<dyn StorageBackend>))
        }
        Err(reason) => {
            tracing::warn!(
                target: "gpui_starter::storage",
                error = %reason,
                "storage degraded: opfs sqlite worker unavailable"
            );
            let initial = StorageSnapshot {
                last_migration_result: Some("opfs sqlite unavailable".to_string()),
                last_error: Some(reason),
                ..StorageSnapshot::default()
            };
            (initial, None)
        }
    };
    let supported = runtime.is_some();

    set_capabilities(supported, &initial, cx);
    cx.set_global(initial);

    if let Some(backend) = runtime {
        cx.spawn(async move |cx| {
            let health = backend.health_check().await;
            let version = backend.schema_version().await;

            let _ = cx.update(|cx| {
                cx.update_global::<StorageSnapshot, _>(|snap, _cx| match (health, version) {
                    (Ok(()), Ok(schema_version)) => {
                        snap.available = true;
                        snap.healthy = true;
                        snap.schema_version = schema_version;
                        snap.last_error = None;
                        snap.last_migration_result = Some(format!(
                            "schema version {schema_version} ready (sqlite-wasm/opfs)"
                        ));
                        tracing::info!(
                            target: "gpui_starter::storage",
                            schema_version,
                            "opfs storage initialized"
                        );
                    }
                    (health_result, version_result) => {
                        let error = health_result
                            .err()
                            .map(|err| err.to_string())
                            .or_else(|| version_result.err().map(|err| err.to_string()))
                            .unwrap_or_else(|| "storage worker failed to initialize".to_string());
                        snap.last_error = Some(error.clone());
                        snap.last_migration_result = Some("migration failed".to_string());
                        tracing::error!(
                            target: "gpui_starter::storage",
                            error = %error,
                            "opfs storage initialization failed"
                        );
                    }
                });
                set_capabilities(true, &snapshot(cx), cx);
            });
        })
        .detach();
    }
}

fn set_capabilities(supported: bool, snapshot: &StorageSnapshot, cx: &mut App) {
    crate::capabilities::set(
        crate::capabilities::Capability::STORAGE,
        capability_status(supported, snapshot),
        cx,
    );
}

pub(super) fn capability_status(
    supported: bool,
    snapshot: &StorageSnapshot,
) -> crate::capabilities::CapabilityStatus {
    crate::capabilities::CapabilityStatus {
        supported,
        enabled: snapshot.available,
        degraded: snapshot.last_error.is_some() || !snapshot.healthy,
        reason: snapshot
            .last_error
            .as_ref()
            .map(|err| format!("storage issue: {err}").into()),
        last_error: snapshot.last_error.clone().map(Into::into),
    }
}

#[cfg(all(not(target_family = "wasm"), feature = "storage-sqlite"))]
pub(super) fn record_health_result(
    snapshot: &mut StorageSnapshot,
    result: Result<(), StorageError>,
) {
    match result {
        Ok(()) => snapshot.healthy = true,
        Err(err) => {
            snapshot.healthy = false;
            snapshot.last_error = Some(err.to_string());
        }
    }
}

pub fn snapshot(cx: &App) -> StorageSnapshot {
    cx.try_global::<StorageSnapshot>()
        .cloned()
        .unwrap_or_default()
}

pub fn run_health_check(cx: &mut App) {
    let Some(runtime) = cx.try_global::<StorageRuntime>().cloned() else {
        return;
    };
    #[cfg(not(target_family = "wasm"))]
    let bg = cx.background_executor().clone();
    cx.spawn(async move |cx| {
        let backend = runtime.backend.clone();
        let version_backend = Arc::clone(&backend);
        #[cfg(not(target_family = "wasm"))]
        let (result, version_result) = {
            let health_task = bg.spawn(async move { backend.health_check().await });
            let version_task = bg.spawn(async move { version_backend.schema_version().await });
            (health_task.await, version_task.await)
        };
        #[cfg(target_family = "wasm")]
        let (result, version_result) = {
            let health = backend.health_check().await;
            let version = version_backend.schema_version().await;
            (health, version)
        };

        let _ = cx.update(|cx| {
            let updated = cx.update_global::<StorageSnapshot, _>(|snap, _cx| {
                match result {
                    Ok(()) => {
                        snap.healthy = true;
                        snap.last_error = None;
                        if let Ok(version) = version_result {
                            snap.schema_version = version;
                        }
                    }
                    Err(err) => {
                        snap.healthy = false;
                        snap.last_error = Some(err.to_string());
                    }
                }
                snap.clone()
            });
            set_capabilities(true, &updated, cx);
        });
    })
    .detach();
}

pub fn run_maintenance(cx: &mut App) {
    let Some(runtime) = cx.try_global::<StorageRuntime>().cloned() else {
        return;
    };
    #[cfg(not(target_family = "wasm"))]
    let bg = cx.background_executor().clone();
    cx.spawn(async move |cx| {
        let backend = runtime.backend.clone();
        #[cfg(not(target_family = "wasm"))]
        let result = bg.spawn(async move { backend.maintenance().await }).await;
        #[cfg(target_family = "wasm")]
        let result = backend.maintenance().await;

        let _ = cx.update(|cx| {
            let updated = cx.update_global::<StorageSnapshot, _>(|snap, _cx| {
                match result {
                    Ok(()) => {
                        snap.last_maintenance_at = Some(chrono::Utc::now().to_rfc3339());
                        snap.last_error = None;
                    }
                    Err(err) => {
                        snap.last_error = Some(err.to_string());
                    }
                }
                snap.clone()
            });
            set_capabilities(true, &updated, cx);
        });
    })
    .detach();
}

pub fn shutdown(cx: &mut App) {
    let snapshot = snapshot(cx);
    tracing::debug!(
        target: "gpui_starter::storage",
        available = snapshot.available,
        healthy = snapshot.healthy,
        db_path = %snapshot.db_path,
        "storage shutdown requested"
    );
}

#[cfg(all(not(target_family = "wasm"), feature = "storage-sqlite"))]
fn db_path(cx: &App) -> PathBuf {
    crate::app_state::paths(cx).data_dir.join("app.db")
}

#[cfg(all(not(target_family = "wasm"), feature = "storage-sqlite"))]
pub(crate) fn init_db(path: &Path) -> anyhow::Result<(rusqlite::Connection, i64)> {
    let conn = open_storage_db(path)?;
    let version = crate::db_migrations::run_migrations(&conn)? as i64;
    Ok((conn, version))
}

#[cfg(all(not(target_family = "wasm"), feature = "storage-sqlite"))]
pub(crate) fn open_storage_db(path: &Path) -> anyhow::Result<rusqlite::Connection> {
    let conn = rusqlite::Connection::open(path)?;
    conn.execute_batch("PRAGMA journal_mode = WAL;\nPRAGMA busy_timeout = 5000;")?;
    Ok(conn)
}
