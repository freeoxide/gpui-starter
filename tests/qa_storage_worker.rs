#[allow(dead_code)]
mod common;

use common::repo_file;

fn collapse(sql: &str) -> String {
    sql.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn the_browser_worker_runs_the_same_migrations_as_the_native_store() {
    let native = repo_file("src/persistence/sqlite/db_migrations.rs");
    let worker = collapse(&repo_file("wasm/sqlite/worker.js"));
    let migrations: Vec<String> = native
        .split("up_sql: r#\"")
        .skip(1)
        .filter_map(|rest| rest.split("\"#").next())
        .map(collapse)
        .collect();
    assert!(!migrations.is_empty(), "db_migrations.rs has no migrations");
    let expected = migrations.len();
    for sql in migrations {
        assert!(
            worker.contains(&sql),
            "worker.js lacks this migration: {sql}"
        );
    }
    let in_worker = worker.matches("sql: ` CREATE TABLE").count();
    assert_eq!(in_worker, expected, "migrations in worker.js");
}
