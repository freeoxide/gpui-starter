// why: bundled libsqlite3-sys has no wasm32-unknown-unknown support.
#[cfg(all(not(target_family = "wasm"), feature = "storage-sqlite"))]
pub mod sqlite;
