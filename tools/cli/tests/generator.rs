use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use gpui_starter::apply;
use gpui_starter::error::{GenError, GenResult};
use gpui_starter::manifest::parse_manifest;
use gpui_starter::plan::{PlanOptions, Wizard};
use gpui_starter::source::{EmbeddedSource, FsSource, Source};
use gpui_starter::state::{JOURNAL_FILE, ProjectState, state_path};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

struct TempRoot {
    path: PathBuf,
}

impl TempRoot {
    fn new(label: &str) -> GenResult<Self> {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("gpui-starter-{label}-{}-{id}", std::process::id()));
        if path.symlink_metadata().is_ok() {
            std::fs::remove_dir_all(&path).map_err(|e| GenError::io(e.to_string()))?;
        }
        std::fs::create_dir_all(&path).map_err(|e| GenError::io(e.to_string()))?;
        Ok(Self { path })
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn source() -> GenResult<Arc<dyn Source>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .map_err(|e| GenError::io(e.to_string()))?;
    Ok(Arc::new(FsSource::new(root)))
}

fn manifest_bytes(source: &Arc<dyn Source>) -> GenResult<Vec<u8>> {
    source.manifest_bytes()
}

fn new_wizard(source: &Arc<dyn Source>, project: PathBuf, preset: &str) -> GenResult<Wizard> {
    let bytes = manifest_bytes(source)?;
    let manifest = parse_manifest(&bytes)?;
    Wizard::for_new(
        manifest,
        bytes,
        source.clone(),
        "test-app",
        preset,
        &[],
        project,
    )
}

fn existing_wizard(source: &Arc<dyn Source>, project: PathBuf) -> GenResult<Wizard> {
    let bytes = manifest_bytes(source)?;
    let manifest = parse_manifest(&bytes)?;
    Wizard::for_existing(manifest, bytes, source.clone(), project)
}

#[test]
fn state_only_requested_add_is_not_a_noop() -> GenResult<()> {
    let source = source()?;
    let root = TempRoot::new("state-only")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "standard")?;
    let plan = wizard.plan_new(PlanOptions { force: false })?;
    apply::apply_plan(&plan)?;

    let before = ProjectState::load(&project)?;
    assert!(
        !before
            .requested_modules
            .iter()
            .any(|id| id == "auth-social")
    );
    assert!(before.resolved_modules.iter().any(|id| id == "auth-social"));

    let wizard = existing_wizard(&source, project.clone())?;
    let plan = wizard.plan_add(&["auth-social".to_string()], PlanOptions { force: false })?;
    assert!(plan.writes.is_empty());
    assert!(plan.deletes.is_empty());
    assert!(!plan.is_noop());
    apply::apply_plan(&plan)?;

    let after = ProjectState::load(&project)?;
    assert!(after.requested_modules.iter().any(|id| id == "auth-social"));
    assert!(after.resolved_modules.iter().any(|id| id == "auth-social"));

    let wizard = existing_wizard(&source, project)?;
    let repeat = wizard.plan_add(&["auth-social".to_string()], PlanOptions { force: false })?;
    assert!(repeat.is_noop());
    Ok(())
}

#[test]
fn existing_wizard_starts_from_requested_not_resolved() -> GenResult<()> {
    let source = source()?;
    let root = TempRoot::new("requested")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "standard")?;
    let plan = wizard.plan_new(PlanOptions { force: false })?;
    apply::apply_plan(&plan)?;

    let state = ProjectState::load(&project)?;
    let wizard = existing_wizard(&source, project)?;
    let requested: BTreeSet<String> = state.requested_modules.iter().cloned().collect();
    let resolved: BTreeSet<String> = state.resolved_modules.iter().cloned().collect();
    assert_eq!(wizard.initial_requested, requested);
    assert!(resolved.contains("auth-social"));
    assert!(!requested.contains("auth-social"));

    let plan = wizard.plan_desired(&wizard.initial_requested, PlanOptions { force: false })?;
    assert!(plan.is_noop());
    Ok(())
}

#[test]
fn apply_writes_state_only_plan_and_matching_gitignore() -> GenResult<()> {
    let source = source()?;
    let root = TempRoot::new("gitignore")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "minimal")?;
    let plan = wizard.plan_new(PlanOptions { force: false })?;
    apply::apply_plan(&plan)?;
    let gitignore = std::fs::read_to_string(project.join(".gitignore"))
        .map_err(|e| GenError::io(e.to_string()))?;
    assert!(gitignore.contains(".gpui-starter.journal.json"));
    assert!(gitignore.contains("*.gpui-starter-tmp"));
    assert!(gitignore.contains("*.gpui-starter-staging/"));
    assert!(gitignore.contains(".gpui-starter.lock"));
    Ok(())
}

#[test]
fn recover_sweeps_tmp_files_and_preserves_foreign_staging() -> GenResult<()> {
    let source = source()?;
    let root = TempRoot::new("recover")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "minimal")?;
    let plan = wizard.plan_new(PlanOptions { force: false })?;
    apply::apply_plan(&plan)?;

    let tmp = project.join("src").join("lib.rs.gpui-starter-tmp");
    let nested_dir = project.join("nested").join("deep");
    std::fs::create_dir_all(&nested_dir).map_err(|e| GenError::io(e.to_string()))?;
    let nested_tmp = nested_dir.join("ghost.gpui-starter-tmp");
    std::fs::write(&tmp, b"x").map_err(|e| GenError::io(e.to_string()))?;
    std::fs::write(&nested_tmp, b"x").map_err(|e| GenError::io(e.to_string()))?;

    let recovered = apply::recover(&project)?;
    assert!(!recovered);
    assert!(!tmp.exists());
    assert!(!nested_tmp.exists());

    let staging = apply::staging_path(&project);
    std::fs::create_dir_all(&staging).map_err(|e| GenError::io(e.to_string()))?;
    let user_file = staging.join("keep.txt");
    std::fs::write(&user_file, b"keep").map_err(|e| GenError::io(e.to_string()))?;
    let recovered = apply::recover(&project)?;
    assert!(!recovered);
    assert!(user_file.exists());
    Ok(())
}

#[test]
fn recover_keeps_journal_when_state_backup_is_missing() -> GenResult<()> {
    let source = source()?;
    let root = TempRoot::new("rollback")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "minimal")?;
    let plan = wizard.plan_new(PlanOptions { force: false })?;
    apply::apply_plan(&plan)?;

    let journal_path = project.join(JOURNAL_FILE);
    let journal = serde_json::json!({
        "phase": "applying",
        "entries": [],
        "state_existed": true,
        "state_link_target": null
    });
    let text = serde_json::to_string_pretty(&journal)?;
    std::fs::write(&journal_path, text).map_err(|e| GenError::io(e.to_string()))?;
    let staging = apply::staging_path(&project);
    std::fs::create_dir_all(staging.join("backup")).map_err(|e| GenError::io(e.to_string()))?;

    let result = apply::recover(&project);
    assert!(result.is_err());
    assert!(journal_path.exists());
    assert!(state_path(&project).exists());
    Ok(())
}

fn embedded_source() -> Arc<dyn Source> {
    Arc::new(EmbeddedSource)
}

fn repo_source() -> Arc<dyn Source> {
    source().expect("repository source")
}

fn round_trip_modules(
    source: &Arc<dyn Source>,
    tier: gpui_starter::manifest::Tier,
) -> GenResult<()> {
    let root = TempRoot::new("roundtrip")?;
    let project = root.path.join("app");
    let bytes = manifest_bytes(source)?;
    let manifest = parse_manifest(&bytes)?;
    let ids: Vec<String> = manifest
        .sorted_modules()
        .iter()
        .filter(|module| module.tier == tier)
        .map(|module| module.id.clone())
        .collect();
    let wizard = Wizard::for_new(
        manifest,
        bytes,
        source.clone(),
        "roundtrip-app",
        "minimal",
        &[],
        project.clone(),
    )?;
    apply::apply_plan(&wizard.plan_new(PlanOptions { force: false })?)?;
    let base = ProjectState::load(&project)?;
    for module_id in ids {
        let wizard = existing_wizard(source, project.clone())?;
        apply::apply_plan(&wizard.plan_add(
            std::slice::from_ref(&module_id),
            PlanOptions { force: false },
        )?)?;
        let added = ProjectState::load(&project)?;
        assert!(added.resolved_modules.iter().any(|id| id == &module_id));
        let wizard = existing_wizard(source, project.clone())?;
        apply::apply_plan(&wizard.plan_remove(
            std::slice::from_ref(&module_id),
            false,
            PlanOptions { force: false },
        )?)?;
        let removed = ProjectState::load(&project)?;
        assert_eq!(removed, base, "round-trip changed state for {module_id}");
    }
    Ok(())
}

#[test]
fn supported_modules_add_then_remove_round_trip() -> GenResult<()> {
    round_trip_modules(&embedded_source(), gpui_starter::manifest::Tier::Addable)
}

#[test]
fn experimental_modules_add_then_remove_round_trip() -> GenResult<()> {
    if std::env::var_os("GENERATOR_EXPERIMENTAL").is_none() {
        return Ok(());
    }
    round_trip_modules(
        &embedded_source(),
        gpui_starter::manifest::Tier::Experimental,
    )
}
#[test]
fn curated_combinations_resolve() -> GenResult<()> {
    let source = embedded_source();
    let root = TempRoot::new("curated")?;
    let cases: [(&str, &[&str]); 2] = [
        ("canvas", &["canvas-showcase", "collab-canvas"]),
        ("audio", &["music", "audio", "microphone"]),
    ];
    for (label, extra) in cases {
        let project = root.path.join(label);
        let bytes = manifest_bytes(&source)?;
        let manifest = parse_manifest(&bytes)?;
        let extras: Vec<String> = extra.iter().map(|id| id.to_string()).collect();
        let wizard = Wizard::for_new(
            manifest,
            bytes,
            source.clone(),
            "curated-app",
            "minimal",
            &extras,
            project,
        )?;
        let plan = wizard.plan_new(PlanOptions { force: false })?;
        for id in extra {
            assert!(plan.resolved_after.contains(*id), "missing {id} in {label}");
        }
    }
    Ok(())
}

#[test]
fn embedded_source_lists_collab_crates_under_demo() -> GenResult<()> {
    let source = embedded_source();
    let listing = source.list_files()?;
    assert!(
        listing
            .iter()
            .any(|path| path.starts_with("demo/collab-protocol/"))
    );
    assert!(
        listing
            .iter()
            .any(|path| path.starts_with("demo/collab-server/"))
    );
    assert!(listing.contains(&"build.rs".to_string()));
    assert!(
        source
            .read_file("demo/collab-protocol/Cargo.toml")?
            .is_some()
    );
    assert!(source.read_file("build.rs")?.is_some());
    Ok(())
}

#[test]
fn generated_project_declares_what_build_rs_uses() -> GenResult<()> {
    let root = TempRoot::new("build-deps")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&embedded_source(), project.clone(), "minimal")?;
    apply::apply_plan(&wizard.plan_new(PlanOptions { force: false })?)?;
    let read = |name: &str| {
        std::fs::read_to_string(project.join(name)).map_err(|e| GenError::io(e.to_string()))
    };
    assert!(read("build.rs")?.contains("winresource::"));
    let cargo: toml::Value =
        toml::from_str(&read("Cargo.toml")?).map_err(|e| GenError::usage(e.to_string()))?;
    let build_deps = &cargo["target"]["cfg(target_os = \"windows\")"]["build-dependencies"];
    assert!(build_deps.get("winresource").is_some());
    Ok(())
}

fn generated_manifest(preset: &str, extra: &[&str]) -> GenResult<toml::Value> {
    let source = repo_source();
    let root = TempRoot::new("manifest")?;
    let project = root.path.join("app");
    let bytes = manifest_bytes(&source)?;
    let extras: Vec<String> = extra.iter().map(|id| id.to_string()).collect();
    let wizard = Wizard::for_new(
        parse_manifest(&bytes)?,
        bytes,
        source,
        "test-app",
        preset,
        &extras,
        project.clone(),
    )?;
    apply::apply_plan(&wizard.plan_new(PlanOptions { force: false })?)?;
    let text = std::fs::read_to_string(project.join("Cargo.toml"))
        .map_err(|e| GenError::io(e.to_string()))?;
    toml::from_str(&text).map_err(|e| GenError::usage(e.to_string()))
}

#[test]
fn dev_dependencies_follow_the_selected_modules() -> GenResult<()> {
    let minimal = generated_manifest("minimal", &[])?;
    let dev = &minimal["dev-dependencies"];
    assert!(dev.get("tempfile").is_some());
    assert!(dev.get("naga").is_none());
    assert_eq!(dev["gpui"]["version"].as_str(), Some("=0.3.0"));
    assert_eq!(dev["gpui"]["features"][0].as_str(), Some("test-support"));
    assert!(minimal["dependencies"].get("tempfile").is_none());
    let native = "cfg(not(target_family = \"wasm\"))";
    assert!(minimal["target"][native].get("dev-dependencies").is_none());

    let extended = generated_manifest("standard", &["wgpu"])?;
    assert!(extended["dev-dependencies"].get("naga").is_some());
    assert!(
        extended["target"][native]["dev-dependencies"]
            .get("argon2")
            .is_some()
    );
    Ok(())
}

#[test]
fn listing_skips_the_website_but_keeps_nested_web_modules() -> GenResult<()> {
    let listing = repo_source().list_files()?;
    assert!(!listing.iter().any(|path| path.starts_with("web/")));
    assert!(listing.iter().any(|path| path == "src/shell/web/mod.rs"));
    Ok(())
}

#[test]
fn target_specific_dependencies_keep_every_declared_target() -> GenResult<()> {
    let cargo = generated_manifest("minimal", &[])?;
    let targets = &cargo["target"];
    for os in ["macos", "windows"] {
        let table = &targets[format!("cfg(target_os = \"{os}\")").as_str()];
        assert!(
            table["dependencies"].get("global-hotkey").is_some(),
            "{os} has no global-hotkey"
        );
    }

    let features = |table: &toml::Value, name: &str| -> Vec<String> {
        table["dependencies"][name]["features"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|value| value.as_str().map(str::to_string))
            .collect()
    };
    let native = &targets["cfg(not(target_family = \"wasm\"))"];
    assert!(!features(&cargo, "tokio").contains(&"net".to_string()));
    assert!(features(native, "tokio").contains(&"net".to_string()));
    let wasm = &targets["cfg(target_family = \"wasm\")"];
    assert!(features(wasm, "chrono").contains(&"wasmbind".to_string()));
    Ok(())
}

#[test]
fn check_cfg_names_only_the_features_left_out() -> GenResult<()> {
    let cargo = generated_manifest("minimal", &["notifications"])?;
    let selected = cargo["features"].as_table().expect("features table");
    let check = cargo["lints"]["rust"]["unexpected_cfgs"]["check-cfg"][0]
        .as_str()
        .expect("check-cfg entry");
    assert!(check.contains("\"updater\""), "{check}");
    for name in selected.keys() {
        assert!(!check.contains(&format!("\"{name}\"")), "{name}: {check}");
    }
    Ok(())
}

#[test]
fn embedded_collab_canvas_round_trip_writes_demo_crates() -> GenResult<()> {
    let source = embedded_source();
    let root = TempRoot::new("embedded-collab")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "minimal")?;
    apply::apply_plan(&wizard.plan_new(PlanOptions { force: false })?)?;
    let wizard = existing_wizard(&source, project.clone())?;
    apply::apply_plan(
        &wizard.plan_add(&["collab-canvas".to_string()], PlanOptions { force: false })?,
    )?;
    assert!(project.join("demo/collab-protocol/Cargo.toml").is_file());
    assert!(project.join("demo/collab-server/Cargo.toml").is_file());
    let state = ProjectState::load(&project)?;
    assert!(
        state
            .files
            .keys()
            .any(|path| path.starts_with("demo/collab-protocol/"))
    );
    Ok(())
}

#[test]
fn recover_removes_owned_staging_with_marker() -> GenResult<()> {
    let source = repo_source();
    let root = TempRoot::new("owned-staging")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "minimal")?;
    apply::apply_plan(&wizard.plan_new(PlanOptions { force: false })?)?;
    let staging = apply::staging_path(&project);
    std::fs::create_dir_all(&staging).map_err(|e| GenError::io(e.to_string()))?;
    std::fs::write(staging.join(".gpui-starter-staging"), b"gpui-starter\n")
        .map_err(|e| GenError::io(e.to_string()))?;
    let recovered = apply::recover(&project)?;
    assert!(!recovered);
    assert!(!staging.exists());
    Ok(())
}

#[cfg(target_family = "unix")]
#[test]
fn recover_keeps_journal_when_rollback_removal_fails() -> GenResult<()> {
    use std::os::unix::fs::PermissionsExt;
    let source = repo_source();
    let root = TempRoot::new("rollback-fails")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "minimal")?;
    apply::apply_plan(&wizard.plan_new(PlanOptions { force: false })?)?;
    let sub = project.join("sub");
    std::fs::create_dir_all(&sub).map_err(|e| GenError::io(e.to_string()))?;
    let victim = sub.join("victim.txt");
    std::fs::write(&victim, b"x").map_err(|e| GenError::io(e.to_string()))?;
    let staging = apply::staging_path(&project);
    std::fs::create_dir_all(staging.join("backup")).map_err(|e| GenError::io(e.to_string()))?;
    std::fs::copy(state_path(&project), staging.join("backup/state"))
        .map_err(|e| GenError::io(e.to_string()))?;
    let journal = serde_json::json!({"phase": "applying", "entries": [{"path": "sub/victim.txt", "existed": false, "backup": null, "link_target": null}], "state_existed": true, "state_link_target": null});
    std::fs::write(
        project.join(JOURNAL_FILE),
        serde_json::to_string_pretty(&journal)?,
    )
    .map_err(|e| GenError::io(e.to_string()))?;
    std::fs::set_permissions(&sub, std::fs::Permissions::from_mode(0o555))
        .map_err(|e| GenError::io(e.to_string()))?;
    let result = apply::recover(&project);
    std::fs::set_permissions(&sub, std::fs::Permissions::from_mode(0o755))
        .map_err(|e| GenError::io(e.to_string()))?;
    assert!(result.is_err(), "rollback removal failure must propagate");
    assert!(project.join(JOURNAL_FILE).exists());
    assert!(victim.exists());
    Ok(())
}

#[test]
fn recover_cleans_committed_journal_and_staging() -> GenResult<()> {
    let source = repo_source();
    let root = TempRoot::new("committed")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "minimal")?;
    apply::apply_plan(&wizard.plan_new(PlanOptions { force: false })?)?;
    let before = ProjectState::load(&project)?;
    let staging = apply::staging_path(&project);
    std::fs::create_dir_all(staging.join("backup")).map_err(|e| GenError::io(e.to_string()))?;
    std::fs::write(staging.join(".gpui-starter-staging"), b"gpui-starter\n")
        .map_err(|e| GenError::io(e.to_string()))?;
    let journal = serde_json::json!({"phase": "committed", "entries": [], "state_existed": true, "state_link_target": null});
    std::fs::write(
        project.join(JOURNAL_FILE),
        serde_json::to_string_pretty(&journal)?,
    )
    .map_err(|e| GenError::io(e.to_string()))?;
    let recovered = apply::recover(&project)?;
    assert!(recovered);
    assert!(!project.join(JOURNAL_FILE).exists());
    assert!(!staging.exists());
    assert_eq!(ProjectState::load(&project)?, before);
    Ok(())
}

#[test]
fn recover_rejects_malformed_journal_and_keeps_it() -> GenResult<()> {
    let source = repo_source();
    let root = TempRoot::new("bad-journal")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "minimal")?;
    apply::apply_plan(&wizard.plan_new(PlanOptions { force: false })?)?;
    let journal_path = project.join(JOURNAL_FILE);
    std::fs::write(&journal_path, b"not json").map_err(|e| GenError::io(e.to_string()))?;
    let wizard = existing_wizard(&source, project.clone())?;
    let plan = wizard.plan_regen(PlanOptions { force: false })?;
    assert!(apply::apply_plan(&plan).is_err());
    assert!(journal_path.exists());
    Ok(())
}
struct FallbackSource {
    inner: FsSource,
    migration_file: bool,
}

const STUB_MIGRATION_PATH: &str = "src/persistence/sqlite/001.sql";

impl Source for FallbackSource {
    fn manifest_bytes(&self) -> GenResult<Vec<u8>> {
        let bytes = self.inner.manifest_bytes()?;
        if !self.migration_file {
            return Ok(bytes);
        }
        let text = String::from_utf8_lossy(&bytes).into_owned();
        let text = text.replace(
            "{ version = 1, name = \"kv_store\" }",
            "{ version = 1, name = \"kv_store\", file = \"src/persistence/sqlite/001.sql\" }",
        );
        Ok(text.into_bytes())
    }
    fn read_file(&self, rel: &str) -> GenResult<Option<Vec<u8>>> {
        if rel == "src/shell/page.rs" {
            return Ok(Some(b"pub enum Page { Home }\n".to_vec()));
        }
        if self.migration_file && rel == STUB_MIGRATION_PATH {
            return Ok(Some(b"CREATE TABLE kv_store (k TEXT);\n".to_vec()));
        }
        self.inner.read_file(rel)
    }
    fn list_files(&self) -> GenResult<Vec<String>> {
        let mut files = self.inner.list_files()?;
        if self.migration_file {
            files.push(STUB_MIGRATION_PATH.to_string());
            files.sort();
        }
        Ok(files)
    }
}

fn fallback_source() -> GenResult<Arc<dyn Source>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .map_err(|e| GenError::io(e.to_string()))?;
    Ok(Arc::new(FallbackSource {
        inner: FsSource::new(root),
        migration_file: false,
    }))
}

fn fallback_source_with_migration_file() -> GenResult<Arc<dyn Source>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .map_err(|e| GenError::io(e.to_string()))?;
    Ok(Arc::new(FallbackSource {
        inner: FsSource::new(root),
        migration_file: true,
    }))
}

#[test]
fn fallback_mode_renders_wiring_and_tombstone_migrations() -> GenResult<()> {
    let repo = repo_source();
    let bytes = manifest_bytes(&repo)?;
    let manifest = parse_manifest(&bytes)?;
    let stub: Arc<dyn Source> = fallback_source()?;
    let root = TempRoot::new("fallback")?;
    let project = root.path.join("app");
    let wizard = Wizard::for_new(
        manifest.clone(),
        bytes.clone(),
        stub.clone(),
        "fallback-app",
        "minimal",
        &["storage-sqlite".to_string()],
        project.clone(),
    )?;
    let plan = wizard.plan_new(PlanOptions { force: false })?;
    for path in [
        "src/shell/page.rs",
        "src/shell/registry.rs",
        "src/services/command_table.rs",
        "src/app/module_init.rs",
        "src/features/pages/mod.rs",
        "src/state/migrations.rs",
    ] {
        assert!(
            plan.writes.iter().any(|file| file.path == path),
            "missing rendered {path}"
        );
    }
    let migrations = plan
        .writes
        .iter()
        .find(|file| file.path == "src/state/migrations.rs")
        .expect("migrations");
    let migrations_text = String::from_utf8_lossy(&migrations.bytes);
    assert!(migrations_text.contains("\"1\""), "{migrations_text}");
    assert!(
        migrations_text.contains("tombstone: false"),
        "{migrations_text}"
    );
    apply::apply_plan(&plan)?;
    let wizard = existing_wizard(&stub, project)?;
    let plan = wizard.plan_remove(
        &["storage-sqlite".to_string()],
        false,
        PlanOptions { force: false },
    )?;
    let migrations = plan
        .writes
        .iter()
        .find(|file| file.path == "src/state/migrations.rs")
        .expect("migrations after remove");
    let migrations_text = String::from_utf8_lossy(&migrations.bytes);
    assert!(
        migrations_text.contains("tombstone: true"),
        "{migrations_text}"
    );
    Ok(())
}
#[test]
fn fallback_mode_keeps_removed_migration_file_as_tombstone() -> GenResult<()> {
    let stub = fallback_source_with_migration_file()?;
    let bytes = manifest_bytes(&stub)?;
    let manifest = parse_manifest(&bytes)?;
    let root = TempRoot::new("fallback-kept")?;
    let project = root.path.join("app");
    let wizard = Wizard::for_new(
        manifest,
        bytes,
        stub.clone(),
        "fallback-kept",
        "minimal",
        &["storage-sqlite".to_string()],
        project.clone(),
    )?;
    apply::apply_plan(&wizard.plan_new(PlanOptions { force: false })?)?;
    let sql_path = project.join(STUB_MIGRATION_PATH);
    assert!(sql_path.is_file());
    let wizard = existing_wizard(&stub, project.clone())?;
    let plan = wizard.plan_remove(
        &["storage-sqlite".to_string()],
        false,
        PlanOptions { force: false },
    )?;
    assert!(!plan.deletes.iter().any(|path| path == STUB_MIGRATION_PATH));
    apply::apply_plan(&plan)?;
    assert!(sql_path.is_file());
    let state = ProjectState::load(&project)?;
    assert_eq!(
        state
            .files
            .get(STUB_MIGRATION_PATH)
            .map(|entry| entry.owner.as_str()),
        Some("tombstone:storage-sqlite")
    );
    Ok(())
}

#[test]
fn remove_with_ghost_resolved_module_errors_instead_of_panicking() -> GenResult<()> {
    let source = repo_source();
    let root = TempRoot::new("ghost-resolved")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "minimal")?;
    apply::apply_plan(&wizard.plan_new(PlanOptions { force: false })?)?;
    let mut state = ProjectState::load(&project)?;
    state.resolved_modules.push("ghost-module".to_string());
    std::fs::write(state_path(&project), state.to_bytes()?)
        .map_err(|e| GenError::io(e.to_string()))?;
    let wizard = existing_wizard(&source, project)?;
    let result = wizard.plan_remove(&["form".to_string()], false, PlanOptions { force: false });
    let error = result.expect_err("ghost resolved module must be an error");
    assert!(error.message.contains("ghost-module"), "{error:?}");
    Ok(())
}
#[test]
fn manifest_validation_rejects_bad_ids_features_variants_and_ports() {
    let cases: [(&str, &[&str]); 5] = [
        (
            "duplicate module id",
            &[
                "[[modules]]\nid=\"a\"\n[[modules]]\nid=\"a\"\n",
                "duplicate module a",
            ] as &[&str],
        ),
        (
            "empty module id",
            &["[[modules]]\nid=\"\"\n", "non-empty"] as &[&str],
        ),
        (
            "bad variant",
            &[
                "[module.m]\npages=[{variant=\"bad-variant\",host=\"h\"}]\n",
                "not a valid Rust identifier",
            ] as &[&str],
        ),
        (
            "default feature",
            &["[module.m]\nfeature=\"default\"\n", "invalid cargo feature"] as &[&str],
        ),
        (
            "oversized port",
            &[
                "[module.m]\nserver={crate=\"x-server\",port=70000}\n",
                "invalid port",
            ] as &[&str],
        ),
    ];
    for (label, parts) in cases {
        let error = parse_manifest(parts[0].as_bytes()).expect_err(label);
        assert!(error.message.contains(parts[1]), "{label}: {error:?}");
    }
}

#[test]
fn glob_match_handles_star_star_and_question_without_backtracking() {
    use gpui_starter::source::glob_match;
    assert!(!glob_match(
        "src/*a*a*a*a*a*a*a*a*b.rs",
        "src/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.rs"
    ));
    assert!(glob_match("src/**/x.rs", "src/a/b/c/x.rs"));
    assert!(glob_match("src/?.rs", "src/a.rs"));
    assert!(glob_match("src/*a*b*.rs", "src/aXbY.rs"));
    assert!(!glob_match("src/*.rs", "src/a/b.rs"));
}

#[test]
fn recover_rejects_journal_with_traversal_path() -> GenResult<()> {
    let source = repo_source();
    let root = TempRoot::new("journal-traversal")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "minimal")?;
    apply::apply_plan(&wizard.plan_new(PlanOptions { force: false })?)?;
    let victim = root.path.join("victim.txt");
    std::fs::write(&victim, b"keep").map_err(|e| GenError::io(e.to_string()))?;
    let staging = apply::staging_path(&project);
    std::fs::create_dir_all(staging.join("backup")).map_err(|e| GenError::io(e.to_string()))?;
    std::fs::copy(state_path(&project), staging.join("backup/state"))
        .map_err(|e| GenError::io(e.to_string()))?;
    let journal = serde_json::json!({"phase": "applying", "entries": [{"path": "../victim.txt", "existed": false, "backup": null, "link_target": null}], "state_existed": true, "state_link_target": null});
    std::fs::write(
        project.join(JOURNAL_FILE),
        serde_json::to_string_pretty(&journal)?,
    )
    .map_err(|e| GenError::io(e.to_string()))?;
    let result = apply::recover(&project);
    assert!(result.is_err(), "traversal journal must be rejected");
    assert_eq!(
        std::fs::read(&victim).map_err(|e| GenError::io(e.to_string()))?,
        b"keep"
    );
    assert!(project.join(JOURNAL_FILE).exists());
    Ok(())
}

#[cfg(target_family = "unix")]
#[test]
fn plan_rejects_symlinked_ancestor_directory() -> GenResult<()> {
    let source = repo_source();
    let root = TempRoot::new("symlink-ancestor")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "minimal")?;
    apply::apply_plan(&wizard.plan_new(PlanOptions { force: false })?)?;
    let pages = project.join("src/features/pages");
    let saved = root.path.join("pages-real");
    let external = root.path.join("external");
    std::fs::create_dir_all(&external).map_err(|e| GenError::io(e.to_string()))?;
    std::fs::rename(&pages, &saved).map_err(|e| GenError::io(e.to_string()))?;
    std::os::unix::fs::symlink(&external, &pages).map_err(|e| GenError::io(e.to_string()))?;
    let wizard = existing_wizard(&source, project)?;
    let result = wizard.plan_add(&["form".to_string()], PlanOptions { force: false });
    let error = result.expect_err("symlink ancestor must be rejected");
    assert!(error.message.contains("symlink"), "{error:?}");
    Ok(())
}

#[test]
fn apply_reverifies_tracked_files_tampered_after_planning() -> GenResult<()> {
    let source = repo_source();
    let root = TempRoot::new("toctou")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "minimal")?;
    apply::apply_plan(&wizard.plan_new(PlanOptions { force: false })?)?;
    let wizard = existing_wizard(&source, project.clone())?;
    let plan = wizard.plan_add(&["form".to_string()], PlanOptions { force: false })?;
    let cargo_toml = project.join("Cargo.toml");
    let mut tampered =
        std::fs::read_to_string(&cargo_toml).map_err(|e| GenError::io(e.to_string()))?;
    tampered.push_str("# tamper-marker\n");
    std::fs::write(&cargo_toml, &tampered).map_err(|e| GenError::io(e.to_string()))?;
    let error = apply::apply_plan(&plan).expect_err("tampered tracked file must block apply");
    assert_eq!(error.code, 3, "{error:?}");
    assert!(
        std::fs::read_to_string(&cargo_toml)
            .map_err(|e| GenError::io(e.to_string()))?
            .contains("tamper-marker")
    );
    Ok(())
}

#[cfg(target_family = "unix")]
#[test]
fn recover_tolerates_unreadable_directories_in_tmp_sweep() -> GenResult<()> {
    use std::os::unix::fs::PermissionsExt;
    let source = repo_source();
    let root = TempRoot::new("sweep-tolerant")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "minimal")?;
    apply::apply_plan(&wizard.plan_new(PlanOptions { force: false })?)?;
    let private_dir = project.join("private_dir");
    std::fs::create_dir_all(&private_dir).map_err(|e| GenError::io(e.to_string()))?;
    std::fs::write(private_dir.join("x.gpui-starter-tmp"), b"x")
        .map_err(|e| GenError::io(e.to_string()))?;
    std::fs::set_permissions(&private_dir, std::fs::Permissions::from_mode(0o000))
        .map_err(|e| GenError::io(e.to_string()))?;
    let result = apply::recover(&project);
    std::fs::set_permissions(&private_dir, std::fs::Permissions::from_mode(0o755))
        .map_err(|e| GenError::io(e.to_string()))?;
    assert!(!result?, "no journal: recovery is a no-op");
    Ok(())
}
#[test]
fn journal_validation_rejects_reserved_paths_state_backup_and_unknown_phase() -> GenResult<()> {
    let source = repo_source();
    let root = TempRoot::new("journal-validation")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "minimal")?;
    apply::apply_plan(&wizard.plan_new(PlanOptions { force: false })?)?;
    let staging = apply::staging_path(&project);
    std::fs::create_dir_all(staging.join("backup")).map_err(|e| GenError::io(e.to_string()))?;
    std::fs::copy(state_path(&project), staging.join("backup/state"))
        .map_err(|e| GenError::io(e.to_string()))?;
    let journals = [
        serde_json::json!({"phase": "applying", "entries": [{"path": ".gpui-starter.json", "existed": true, "backup": "0", "link_target": null}], "state_existed": false, "state_link_target": null}),
        serde_json::json!({"phase": "applying", "entries": [{"path": "src/lib.rs", "existed": true, "backup": "state", "link_target": null}], "state_existed": false, "state_link_target": null}),
        serde_json::json!({"phase": "bogus-phase", "entries": [], "state_existed": false, "state_link_target": null}),
        serde_json::json!({"phase": "applying", "entries": [{"path": "src/lib.rs", "existed": true, "backup": "0", "link_target": "other"}], "state_existed": false, "state_link_target": null}),
    ];
    for journal in journals {
        std::fs::write(
            project.join(JOURNAL_FILE),
            serde_json::to_string_pretty(&journal)?,
        )
        .map_err(|e| GenError::io(e.to_string()))?;
        assert!(apply::recover(&project).is_err(), "{journal}");
        assert!(project.join(JOURNAL_FILE).exists());
    }
    Ok(())
}

#[cfg(target_family = "unix")]
#[test]
fn rollback_rejects_symlinked_backup_file() -> GenResult<()> {
    let source = repo_source();
    let root = TempRoot::new("backup-symlink")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "minimal")?;
    apply::apply_plan(&wizard.plan_new(PlanOptions { force: false })?)?;
    let secret = root.path.join("secret.txt");
    std::fs::write(&secret, b"secret").map_err(|e| GenError::io(e.to_string()))?;
    let staging = apply::staging_path(&project);
    std::fs::create_dir_all(staging.join("backup")).map_err(|e| GenError::io(e.to_string()))?;
    std::os::unix::fs::symlink(&secret, staging.join("backup/0"))
        .map_err(|e| GenError::io(e.to_string()))?;
    std::fs::copy(state_path(&project), staging.join("backup/state"))
        .map_err(|e| GenError::io(e.to_string()))?;
    let journal = serde_json::json!({"phase": "applying", "entries": [{"path": "src/lib.rs", "existed": true, "backup": "0", "link_target": null}], "state_existed": true, "state_link_target": null});
    std::fs::write(
        project.join(JOURNAL_FILE),
        serde_json::to_string_pretty(&journal)?,
    )
    .map_err(|e| GenError::io(e.to_string()))?;
    let before =
        std::fs::read(project.join("src/lib.rs")).map_err(|e| GenError::io(e.to_string()))?;
    assert!(apply::recover(&project).is_err());
    assert_eq!(
        std::fs::read(project.join("src/lib.rs")).map_err(|e| GenError::io(e.to_string()))?,
        before
    );
    assert!(project.join(JOURNAL_FILE).exists());
    Ok(())
}

#[test]
fn apply_blocks_user_file_appearing_after_planning() -> GenResult<()> {
    let source = repo_source();
    let root = TempRoot::new("untracked-appeared")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "minimal")?;
    apply::apply_plan(&wizard.plan_new(PlanOptions { force: false })?)?;
    let lock_path = project.join("Cargo.lock");
    std::fs::remove_file(&lock_path).map_err(|e| GenError::io(e.to_string()))?;
    let wizard = existing_wizard(&source, project.clone())?;
    let plan = wizard.plan_regen(PlanOptions { force: false })?;
    assert!(plan.writes.iter().any(|file| file.path == "Cargo.lock"));
    std::fs::write(&lock_path, b"USER-LOCK").map_err(|e| GenError::io(e.to_string()))?;
    let error = apply::apply_plan(&plan).expect_err("appeared user file must block apply");
    assert_eq!(error.code, 3, "{error:?}");
    assert_eq!(
        std::fs::read(&lock_path).map_err(|e| GenError::io(e.to_string()))?,
        b"USER-LOCK"
    );
    Ok(())
}

#[test]
fn recover_on_missing_project_dir_creates_nothing() -> GenResult<()> {
    let root = TempRoot::new("recover-missing")?;
    let missing = root.path.join("nope");
    assert!(!apply::recover(&missing)?);
    assert!(!missing.exists());
    Ok(())
}

#[cfg(target_family = "unix")]
#[test]
fn stale_garbage_lock_is_broken_but_fresh_garbage_lock_blocks() -> GenResult<()> {
    let source = repo_source();
    let root = TempRoot::new("garbage-lock")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "minimal")?;
    apply::apply_plan(&wizard.plan_new(PlanOptions { force: false })?)?;
    let lock_path = project.join(".gpui-starter.lock");
    let wizard = existing_wizard(&source, project.clone())?;
    let plan = wizard.plan_regen(PlanOptions { force: false })?;
    std::fs::write(&lock_path, b"garbage\n").map_err(|e| GenError::io(e.to_string()))?;
    assert!(
        apply::apply_plan(&plan).is_err(),
        "fresh garbage lock must block"
    );
    let file = std::fs::OpenOptions::new()
        .write(true)
        .open(&lock_path)
        .map_err(|e| GenError::io(e.to_string()))?;
    file.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(60))
        .map_err(|e| GenError::io(e.to_string()))?;
    apply::apply_plan(&plan)?;
    assert!(!lock_path.exists());
    Ok(())
}

#[test]
fn manifest_rejects_mixed_module_forms_and_self_conflicts() {
    let mixed = "[module.a]\n[[modules]]\nid=\"b\"\n";
    let error = parse_manifest(mixed.as_bytes()).expect_err("mixed forms");
    assert!(error.message.contains("not both"), "{error:?}");
    let self_conflict = "[module.a]\nconflicts=[\"a\"]\n";
    let error = parse_manifest(self_conflict.as_bytes()).expect_err("self conflict");
    assert!(error.message.contains("conflicts with itself"), "{error:?}");
}
#[test]
fn journal_validation_rejects_normalized_reserved_paths_and_empty_state_link() -> GenResult<()> {
    let source = repo_source();
    let root = TempRoot::new("journal-normalized")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "minimal")?;
    apply::apply_plan(&wizard.plan_new(PlanOptions { force: false })?)?;
    let state_before =
        std::fs::read(state_path(&project)).map_err(|e| GenError::io(e.to_string()))?;
    let staging = apply::staging_path(&project);
    std::fs::create_dir_all(staging.join("backup")).map_err(|e| GenError::io(e.to_string()))?;
    std::fs::write(staging.join("backup/0"), b"PWNED").map_err(|e| GenError::io(e.to_string()))?;
    std::fs::copy(state_path(&project), staging.join("backup/state"))
        .map_err(|e| GenError::io(e.to_string()))?;
    let journals = [
        serde_json::json!({"phase": "applying", "entries": [{"path": "./.gpui-starter.json", "existed": true, "backup": "0", "link_target": null}], "state_existed": true, "state_link_target": null}),
        serde_json::json!({"phase": "applying", "entries": [], "state_existed": true, "state_link_target": ""}),
    ];
    for journal in journals {
        std::fs::write(
            project.join(JOURNAL_FILE),
            serde_json::to_string_pretty(&journal)?,
        )
        .map_err(|e| GenError::io(e.to_string()))?;
        assert!(apply::recover(&project).is_err(), "{journal}");
        assert_eq!(
            std::fs::read(state_path(&project)).map_err(|e| GenError::io(e.to_string()))?,
            state_before
        );
        assert!(project.join(JOURNAL_FILE).exists());
    }
    Ok(())
}

#[cfg(target_family = "unix")]
#[test]
fn apply_blocks_symlink_appearing_at_untracked_write_path() -> GenResult<()> {
    let source = repo_source();
    let root = TempRoot::new("untracked-symlink")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "minimal")?;
    apply::apply_plan(&wizard.plan_new(PlanOptions { force: false })?)?;
    let lock_path = project.join("Cargo.lock");
    std::fs::remove_file(&lock_path).map_err(|e| GenError::io(e.to_string()))?;
    let victim = root.path.join("victim.txt");
    std::fs::write(&victim, b"keep").map_err(|e| GenError::io(e.to_string()))?;
    let wizard = existing_wizard(&source, project.clone())?;
    let plan = wizard.plan_regen(PlanOptions { force: false })?;
    std::os::unix::fs::symlink(&victim, &lock_path).map_err(|e| GenError::io(e.to_string()))?;
    let error = apply::apply_plan(&plan).expect_err("symlink at untracked write path must block");
    assert_eq!(error.code, 3, "{error:?}");
    assert_eq!(
        std::fs::read(&victim).map_err(|e| GenError::io(e.to_string()))?,
        b"keep"
    );
    Ok(())
}

#[test]
fn manifest_rejects_mixed_same_key_forms_alias_self_require_and_feature_id_collision() {
    let mixed = "[modules.a]\n[[modules.b]]\nid=\"b\"\n";
    let error = parse_manifest(mixed.as_bytes()).expect_err("mixed same-key forms");
    assert!(error.message.contains("not both"), "{error:?}");
    let alias_self = "[module.a]\nfeature=\"fa\"\nrequires=[\"fa\"]\n";
    let error = parse_manifest(alias_self.as_bytes()).expect_err("alias self-require");
    assert!(error.message.contains("requires itself"), "{error:?}");
    let collision = "[module.a]\nfeature=\"b\"\n[module.b]\n";
    let error = parse_manifest(collision.as_bytes()).expect_err("feature/id collision");
    assert!(error.message.contains("collides"), "{error:?}");
}
#[test]
fn hand_built_plan_duplicate_writes_and_overlapping_deletes_apply_once() -> GenResult<()> {
    let source = repo_source();
    let root = TempRoot::new("plan-dedup")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "minimal")?;
    apply::apply_plan(&wizard.plan_new(PlanOptions { force: false })?)?;
    let wizard = existing_wizard(&source, project.clone())?;
    let mut plan = wizard.plan_add(&["form".to_string()], PlanOptions { force: false })?;
    let first = plan.writes[0].clone();
    plan.writes.push(first.clone());
    plan.deletes.push(first.path.clone());
    plan.deletes.push(first.path.clone());
    apply::apply_plan(&plan)?;
    assert_eq!(
        std::fs::read(project.join(&first.path)).map_err(|e| GenError::io(e.to_string()))?,
        first.bytes
    );
    Ok(())
}

#[test]
fn state_reformat_passes_but_state_tamper_after_planning_blocks() -> GenResult<()> {
    let source = repo_source();
    let root = TempRoot::new("state-semantic")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "minimal")?;
    apply::apply_plan(&wizard.plan_new(PlanOptions { force: false })?)?;
    let state = ProjectState::load(&project)?;
    let compact = serde_json::to_string(&state)?;
    std::fs::write(state_path(&project), compact).map_err(|e| GenError::io(e.to_string()))?;
    let wizard = existing_wizard(&source, project.clone())?;
    let plan = wizard.plan_add(&["form".to_string()], PlanOptions { force: false })?;
    apply::apply_plan(&plan)?;
    let wizard = existing_wizard(&source, project.clone())?;
    let plan = wizard.plan_regen(PlanOptions { force: false })?;
    let mut tampered = ProjectState::load(&project)?;
    tampered.name = "tampered-name".to_string();
    std::fs::write(state_path(&project), tampered.to_bytes()?)
        .map_err(|e| GenError::io(e.to_string()))?;
    let error = apply::apply_plan(&plan).expect_err("state tamper after planning must block");
    assert_eq!(error.code, 3, "{error:?}");
    assert_eq!(ProjectState::load(&project)?.name, "tampered-name");
    Ok(())
}
#[test]
fn manifest_rejects_reverse_array_mixed_form() {
    let text = "[[modules]]\nid=\"a\"\n[modules.b]\n";
    let error = parse_manifest(text.as_bytes()).expect_err("reverse mixed form");
    assert!(error.message.contains("not both"), "{error:?}");
}

#[test]
fn state_with_unknown_field_is_rejected_on_load() -> GenResult<()> {
    let source = repo_source();
    let root = TempRoot::new("state-unknown-field")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "minimal")?;
    apply::apply_plan(&wizard.plan_new(PlanOptions { force: false })?)?;
    let mut value = serde_json::to_value(ProjectState::load(&project)?)?;
    value
        .as_object_mut()
        .expect("state object")
        .insert("bogus_field".to_string(), serde_json::json!(1));
    std::fs::write(state_path(&project), serde_json::to_string_pretty(&value)?)
        .map_err(|e| GenError::io(e.to_string()))?;
    assert!(ProjectState::load(&project).is_err());
    Ok(())
}
#[test]
fn rollback_skips_state_directory_and_completes() -> GenResult<()> {
    let source = repo_source();
    let root = TempRoot::new("state-dir-rollback")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "minimal")?;
    apply::apply_plan(&wizard.plan_new(PlanOptions { force: false })?)?;
    let staging = apply::staging_path(&project);
    std::fs::create_dir_all(staging.join("backup")).map_err(|e| GenError::io(e.to_string()))?;
    std::fs::write(staging.join("backup/0"), b"ORIGINAL-A\n")
        .map_err(|e| GenError::io(e.to_string()))?;
    std::fs::copy(state_path(&project), staging.join("backup/state"))
        .map_err(|e| GenError::io(e.to_string()))?;
    let journal = serde_json::json!({"phase": "applying", "entries": [{"path": "src/lib.rs", "existed": true, "backup": "0", "link_target": null}], "state_existed": true, "state_link_target": null});
    std::fs::write(
        project.join(JOURNAL_FILE),
        serde_json::to_string_pretty(&journal)?,
    )
    .map_err(|e| GenError::io(e.to_string()))?;
    std::fs::remove_file(state_path(&project)).map_err(|e| GenError::io(e.to_string()))?;
    std::fs::create_dir(state_path(&project)).map_err(|e| GenError::io(e.to_string()))?;
    std::fs::write(state_path(&project).join("inner"), b"x")
        .map_err(|e| GenError::io(e.to_string()))?;
    assert!(apply::recover(&project)?);
    assert_eq!(
        std::fs::read(project.join("src/lib.rs")).map_err(|e| GenError::io(e.to_string()))?,
        b"ORIGINAL-A\n"
    );
    assert!(state_path(&project).is_dir());
    assert!(!project.join(JOURNAL_FILE).exists());
    Ok(())
}

#[test]
fn sweep_removes_empty_journal_tmp_directory() -> GenResult<()> {
    let source = repo_source();
    let root = TempRoot::new("tmp-dir-sweep")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "minimal")?;
    apply::apply_plan(&wizard.plan_new(PlanOptions { force: false })?)?;
    let tmp_dir = project.join(".gpui-starter.journal.json.gpui-starter-tmp");
    std::fs::create_dir(&tmp_dir).map_err(|e| GenError::io(e.to_string()))?;
    assert!(!apply::recover(&project)?);
    assert!(!tmp_dir.exists());
    let wizard = existing_wizard(&source, project)?;
    apply::apply_plan(&wizard.plan_regen(PlanOptions { force: false })?)?;
    Ok(())
}
#[test]
fn appearing_state_on_new_project_is_preserved_through_rollback() -> GenResult<()> {
    let source = repo_source();
    let root = TempRoot::new("appearing-state")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "minimal")?;
    let plan = wizard.plan_new(PlanOptions { force: false })?;
    let journal_path = project.join(JOURNAL_FILE);
    let plant_path = state_path(&project);
    let planter = std::thread::spawn(move || {
        while !journal_path.exists() {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let _ = std::fs::write(&plant_path, b"PLANTED-STATE-BYTES");
    });
    let result = apply::apply_plan(&plan);
    let _ = planter.join();
    let error = result.expect_err("planted state must block the new-project apply");
    assert_eq!(error.code, 3, "{error:?}");
    assert_eq!(
        std::fs::read(state_path(&project)).map_err(|e| GenError::io(e.to_string()))?,
        b"PLANTED-STATE-BYTES"
    );
    assert!(!project.join(JOURNAL_FILE).exists());
    Ok(())
}

#[cfg(target_family = "unix")]
#[test]
fn unreadable_state_at_commit_preserves_original_backup() -> GenResult<()> {
    use std::os::unix::fs::PermissionsExt;
    let source = repo_source();
    let root = TempRoot::new("unreadable-state")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "minimal")?;
    apply::apply_plan(&wizard.plan_new(PlanOptions { force: false })?)?;
    let original_state =
        std::fs::read(state_path(&project)).map_err(|e| GenError::io(e.to_string()))?;
    let wizard = existing_wizard(&source, project.clone())?;
    let mut plan = wizard.plan_add(&["form".to_string()], PlanOptions { force: false })?;
    plan.writes[0].bytes = vec![b'x'; 64 * 1024 * 1024];
    let journal_path = project.join(JOURNAL_FILE);
    let target = state_path(&project);
    let chmodder = std::thread::spawn(move || {
        while !journal_path.exists() {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let _ = std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o000));
    });
    let result = apply::apply_plan(&plan);
    let _ = chmodder.join();
    let error = result.expect_err("unreadable state at commit must fail closed");
    assert_eq!(error.code, 1, "{error:?}");
    assert_eq!(
        std::fs::read(state_path(&project)).map_err(|e| GenError::io(e.to_string()))?,
        original_state
    );
    assert!(!project.join(JOURNAL_FILE).exists());
    Ok(())
}

#[cfg(target_family = "unix")]
fn files_under(root: &std::path::Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    let mut found = std::collections::BTreeMap::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir).expect("read project directory") {
            let path = entry.expect("read project entry").path();
            if path.is_dir() {
                pending.push(path);
            } else {
                let bytes = std::fs::read(&path).expect("read project file");
                found.insert(path, bytes);
            }
        }
    }
    found
}

#[cfg(target_family = "unix")]
#[test]
fn a_write_that_fails_last_undoes_every_earlier_write() -> GenResult<()> {
    use std::os::unix::fs::PermissionsExt;
    let source = repo_source();
    let root = TempRoot::new("last-write-fails")?;
    let project = root.path.join("app");
    let wizard = new_wizard(&source, project.clone(), "minimal")?;
    apply::apply_plan(&wizard.plan_new(PlanOptions { force: false })?)?;
    let sealed = project.join("sealed");
    std::fs::create_dir(&sealed).map_err(|e| GenError::io(e.to_string()))?;
    std::fs::write(sealed.join("keep.txt"), b"keep").map_err(|e| GenError::io(e.to_string()))?;
    let before = files_under(&project);

    let wizard = existing_wizard(&source, project.clone())?;
    let mut plan = wizard.plan_add(&["music".to_string()], PlanOptions { force: false })?;
    assert!(
        plan.writes
            .iter()
            .any(|file| before.contains_key(&project.join(&file.path)))
    );
    assert!(
        plan.writes
            .iter()
            .any(|file| !before.contains_key(&project.join(&file.path)))
    );
    let mut blocked = plan.writes[0].clone();
    blocked.path = "sealed/blocked.txt".to_string();
    plan.writes.push(blocked);
    std::fs::set_permissions(&sealed, std::fs::Permissions::from_mode(0o555))
        .map_err(|e| GenError::io(e.to_string()))?;
    let result = apply::apply_plan(&plan);
    std::fs::set_permissions(&sealed, std::fs::Permissions::from_mode(0o755))
        .map_err(|e| GenError::io(e.to_string()))?;

    assert!(result.is_err());
    assert!(files_under(&project) == before, "the project changed");
    assert!(!apply::staging_path(&project).exists());
    Ok(())
}
