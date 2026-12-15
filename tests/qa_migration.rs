//! Kit 1.0.0 migration invariants the compiler cannot check: manifest pins, the single-kit lock graph, the gpui-form re-pin, and the facade.

#[allow(dead_code)]
mod common;

use std::path::PathBuf;

use common::{read_file, repo_file};

/// Returns every `[[package]]` block whose package name matches.
fn lock_blocks<'a>(lock: &'a str, package: &str) -> Vec<&'a str> {
    lock.split("[[package]]")
        .skip(1)
        .filter(|block| {
            block
                .lines()
                .any(|l| l.trim() == format!("name = \"{package}\""))
        })
        .collect()
}

fn block_name(block: &str) -> &str {
    block
        .lines()
        .find_map(|l| l.trim().strip_prefix("name = "))
        .map(|n| n.trim_matches('"'))
        .unwrap_or_default()
}

/// Every `.rs` the root crate compiles (src/, tests/, build.rs) minus
/// this file. Workspace members keep their own gpui dep; not policed.
fn app_sources() -> Vec<(String, String)> {
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let mut files = Vec::new();
    let mut stack = vec![root.join("src"), root.join("tests")];
    while let Some(dir) = stack.pop() {
        let mut entries: Vec<_> = std::fs::read_dir(&dir)
            .unwrap_or_else(|e| panic!("read dir {}: {e}", dir.display()))
            .map(|e| e.unwrap().path())
            .collect();
        entries.sort();
        for path in entries {
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                let content = read_file(&path);
                files.push((path.display().to_string(), content));
            }
        }
    }
    let build = root.join("build.rs");
    if build.exists() {
        files.push((build.display().to_string(), read_file(&build)));
    }
    files.retain(|(path, _)| !path.ends_with("qa_migration.rs"));
    files.sort();
    files
}

fn assert_single_version(lock: &str, package: &str, version: &str) {
    let blocks = lock_blocks(lock, package);
    assert_eq!(
        blocks.len(),
        1,
        "expected exactly one {package} in Cargo.lock, found {} \
         (a second copy reintroduces the gpui-kit-assets links conflict)",
        blocks.len()
    );
    assert!(
        blocks[0].contains(&format!("\nversion = \"{version}\"")),
        "{package} must resolve to {version}"
    );
}

#[test]
fn manifest_declares_only_justified_kit_deps() {
    let manifest = repo_file("Cargo.toml");

    // gpui stays beside gpui-kit for one reason: the pinned gpui-form rev's
    // derives emit ::gpui::Entity/Window/Context into this crate.
    assert!(
        manifest.contains("\ngpui = \"=0.3.0\""),
        "gpui must stay on the official zed 0.3.0 release beside gpui-kit"
    );
    assert!(
        manifest.contains("\ngpui-kit = \"1.0.0\""),
        "Cargo.toml must pin gpui-kit to 1.0.0"
    );
    assert!(
        !manifest.contains("package = \"gpui-pre\""),
        "the gpui-pre snapshot alias must not return"
    );
    // The layer crates are reached through gpui-kit's own re-exports, so a
    // dependency line for one is a regression. Profile tuning entries share
    // the names and are not dependencies; skip those sections.
    for dropped in ["gpui_platform", "gpui-component", "gpui-kit-assets"] {
        let mut in_profile = false;
        let declared = manifest.lines().any(|line| {
            let trimmed = line.trim_start();
            if trimmed.starts_with('[') {
                in_profile = trimmed.starts_with("[profile");
            }
            !in_profile
                && (trimmed.starts_with(&format!("{dropped} "))
                    || trimmed.starts_with(&format!("{dropped}=")))
        });
        assert!(
            !declared,
            "Cargo.toml must not declare {dropped}; gpui-kit already provides \
             it and qa_migration bans its import paths"
        );
    }
}

#[test]
fn lock_graph_holds_one_kit_family() {
    let lock = committed_file("Cargo.lock");

    for (package, version) in [
        ("gpui-kit", "1.0.0"),
        ("gpui-component", "1.0.0"),
        ("gpui-component-macros", "1.0.0"),
        ("gpui-base", "1.0.0"),
        ("gpui-kit-assets", "1.0.0"),
        ("gpui", "0.3.0"),
        ("gpui_platform", "0.3.0"),
    ] {
        assert_single_version(&lock, package, version);
    }
}

/// Reads the HEAD blob. Cargo rewrites a stale working-tree Cargo.lock
/// during resolution; only the committed copy reflects a --locked build.
fn committed_file(path: &str) -> String {
    let dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let output = std::process::Command::new("git")
        .arg("show")
        .arg(format!("HEAD:{path}"))
        .current_dir(&dir)
        .output()
        .unwrap_or_else(|e| panic!("run `git show HEAD:{path}`: {e}"));
    assert!(
        output.status.success(),
        "`git show HEAD:{path}` failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap_or_else(|_| panic!("HEAD:{path} is not utf-8"))
}

#[test]
fn committed_lock_carries_no_removed_dependency() {
    let committed_lock = committed_file("Cargo.lock");
    let own = lock_blocks(&committed_lock, "gpui-starter");
    assert_eq!(
        own.len(),
        1,
        "expected one gpui-starter block in HEAD's Cargo.lock"
    );
    for package in [
        "gpui_platform",
        "gpui-component",
        "gpui-kit-assets",
        "gpui-pre",
    ] {
        // Lock v4 spells a second copy `"name version"`; both must miss.
        assert!(
            !own[0].contains(&format!("\"{package}\""))
                && !own[0].contains(&format!("\"{package} ")),
            "HEAD's Cargo.lock still lists {package} as a direct dependency of \
             gpui-starter while Cargo.toml has dropped it. Cargo rewrites a \
             stale working-tree lock during resolution, so the gates stay \
             green while `cargo build --locked` on the commit fails; stage the \
             regenerated Cargo.lock together with the Cargo.toml change"
        );
    }
}

#[test]
fn gpui_runtime_family_is_unified() {
    let lock = committed_file("Cargo.lock");

    for package in [
        "gpui",
        "gpui-macros",
        "gpui_platform",
        "gpui_platform_apple",
        "gpui_platform_ios",
        "gpui_platform_linux",
        "gpui_platform_macos",
        "gpui_platform_web",
        "gpui_platform_windows",
        "gpui_renderer_d3d11",
        "gpui_renderer_wgpu",
        "gpui_scheduler",
        "gpui_shared_string",
        "gpui_sum_tree",
        "gpui_util",
        "gpui_http_client",
        "gpui_derive_refineable",
        "gpui_refineable",
    ] {
        assert_single_version(&lock, package, "0.3.0");
    }
    assert_single_version(&lock, "gpui-pre-macros", "0.3.16");

    let mut snapshot: Vec<&str> = lock
        .split("[[package]]")
        .skip(1)
        .map(block_name)
        .filter(|name| name.starts_with("gpui-pre"))
        .collect();
    snapshot.sort_unstable();
    assert_eq!(
        snapshot,
        ["gpui-pre-macros"],
        "the gpui-pre snapshot family is gone; only gpui-pre-macros, the \
         kit's facade macro crate, remains"
    );

    let fast: Vec<&str> = lock
        .split("[[package]]")
        .skip(1)
        .filter(|block| block_name(block).starts_with("gpui-fast"))
        .collect();
    for block in &fast {
        let name = block_name(block);
        assert!(
            block.contains("\nversion = \"0.1.23\""),
            "{name} must sit on version 0.1.23; the optional alternate \
             backend stays on one snapshot"
        );
    }
}

#[test]
fn gpui_form_pins_migrated_freeoxide_repo() {
    let manifest = repo_file("Cargo.toml");
    assert!(
        manifest.contains(
            "gpui-form = { package = \"freeoxide-gpui-form\", git = \"https://github.com/hmziqagent/gpui-form\", \
             rev = \"e967e8fa7127cd983f6fe9d524c839e00c92aa0e\" }"
        ),
        "gpui-form must pin the hmziqagent kit-1.0.0 tracking branch byte-exact \
         (package renamed freeoxide-gpui-form; lib name gpui_form)"
    );
    assert!(
        !manifest.contains("stayhydated"),
        "the retired stayhydated fork must not reappear in Cargo.toml"
    );
    assert!(
        !manifest.contains("gpui-form-collection"),
        "gpui-form-collection has no counterpart in the migrated repo"
    );
    assert!(
        manifest
            .contains("gpui-query = { version = \"0.3\", features = [\"hook\"], optional = true }"),
        "the gpui-query requirement must keep matching the bridge's stamped version"
    );
    assert!(
        manifest.contains(
            "gpui-query = { git = \"https://github.com/hmziqagent/gpui-query\", \
             rev = \"fc622eb9b43339217dad71462173aba58e736bdd\" }"
        ),
        "the gpui-query [patch.crates-io] override must stay untouched"
    );

    let lock = committed_file("Cargo.lock");
    assert!(
        !lock.contains("stayhydated"),
        "Cargo.lock must carry zero stayhydated URLs"
    );
    assert!(
        lock_blocks(&lock, "gpui-form-collection").is_empty(),
        "gpui-form-collection must stay absent from the lock"
    );
    assert_single_version(&lock, "freeoxide-gpui-form", "0.11.0");
    let component = lock_blocks(&lock, "freeoxide-gpui-form-component");
    assert_eq!(
        component.len(),
        1,
        "expected one freeoxide-gpui-form-component in HEAD's Cargo.lock"
    );
    assert!(
        !component[0].contains("\"jiff 0."),
        "the form component must build on the kit's jiff 1 line, not a 0.2 copy"
    );
    let query = lock_blocks(&lock, "gpui-query");
    assert_eq!(
        query.len(),
        1,
        "expected exactly one gpui-query in Cargo.lock"
    );
    assert!(
        query[0].contains(
            "source = \
             \"git+https://github.com/hmziqagent/gpui-query?rev=fc622eb9b43339217dad71462173aba58e736bdd"
        ),
        "gpui-query must resolve from the hmziqagent git source"
    );
    assert!(
        query[0].contains("\nversion = \"0.3.1\""),
        "gpui-query must resolve to 0.3.1"
    );
}

#[test]
fn satellites_stay_on_form_repo_registry_lines() {
    let lock = committed_file("Cargo.lock");

    let koruma: Vec<&str> = lock
        .split("[[package]]")
        .skip(1)
        .filter(|block| {
            let name = block_name(block);
            name == "koruma" || name.starts_with("koruma-")
        })
        .collect();
    assert!(
        koruma.len() >= 2,
        "expected the koruma family in Cargo.lock, found {}",
        koruma.len()
    );
    for block in &koruma {
        let name = block_name(block);
        assert_eq!(
            lock_blocks(&lock, name).len(),
            1,
            "{name} must exist as exactly one copy in Cargo.lock"
        );
        assert!(
            block.contains("\nversion = \"0.9.0\""),
            "{name} must resolve to 0.9.0"
        );
        assert!(
            block.contains("source = \"registry+https://github.com/rust-lang/crates.io-index\""),
            "{name} must resolve from the registry, not a git/path duplicate"
        );
    }

    let own = lock_blocks(&lock, "gpui-starter");
    assert_eq!(
        own.len(),
        1,
        "expected one gpui-starter block in Cargo.lock"
    );
    assert!(
        !own[0].contains("es-fluent"),
        "gpui-starter must declare no es-fluent dependency; i18n runs on rust-i18n"
    );

    let mut es_fluent: Vec<&str> = lock
        .split("[[package]]")
        .skip(1)
        .map(block_name)
        .filter(|name| name.starts_with("es-fluent"))
        .collect();
    es_fluent.sort_unstable();
    assert_eq!(
        es_fluent,
        ["es-fluent-build", "es-fluent-shared", "es-fluent-toml"],
        "the app-facing es-fluent crates left with the rust-i18n migration; only \
         koruma-collection 0.9.0's non-optional build chain legitimately remains"
    );
    for name in es_fluent {
        let blocks = lock_blocks(&lock, name);
        assert_eq!(
            blocks.len(),
            1,
            "{name} must exist as exactly one copy in Cargo.lock"
        );
        assert!(
            blocks[0]
                .contains("source = \"registry+https://github.com/rust-lang/crates.io-index\""),
            "{name} must resolve from the registry, not a git/path duplicate"
        );
    }

    let i18n = lock_blocks(&lock, "rust-i18n");
    assert_eq!(
        i18n.len(),
        1,
        "expected exactly one rust-i18n in Cargo.lock — the app, gpui-kit, and \
         the gpui-form bridge must share one backend"
    );
    assert!(
        i18n[0].contains("\nversion = \"4."),
        "rust-i18n must resolve to major 4, the line gpui-kit 1.0.0 builds against"
    );
}

#[test]
fn gpui_form_resolves_from_freeoxide_git_unpatched() {
    let manifest = repo_file("Cargo.toml");
    assert!(
        !manifest.contains("[patch.\"https://github.com/hmziqagent/gpui-form\"]"),
        "the retired gpui-form [patch] table must not reappear; the pinned \
         rev is reachable upstream and resolves from git without it"
    );

    let lock = committed_file("Cargo.lock");
    let blocks = lock_blocks(&lock, "freeoxide-gpui-form");
    assert_eq!(
        blocks.len(),
        1,
        "expected exactly one freeoxide-gpui-form in Cargo.lock"
    );
    assert!(
        blocks[0].contains(
            "source = \"git+https://github.com/hmziqagent/gpui-form?rev=e967e8fa7127cd983f6fe9d524c839e00c92aa0e"
        ),
        "gpui-form must resolve from the hmziqagent git source at the pinned rev"
    );
}

/// A line reduced to code: string literals blanked and the trailing `//`
/// comment cut. A `'"'` char literal blanks the rest of its line.
fn code_only(line: &str) -> String {
    let mut code = String::with_capacity(line.len());
    let mut in_string = false;
    let mut escaped = false;
    for c in line.chars() {
        if in_string {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_string = false;
            }
        } else if c == '"' {
            in_string = true;
        } else {
            code.push(c);
        }
    }
    let end = code.find("//").unwrap_or(code.len());
    code.truncate(end);
    code
}

/// Whether `token` appears word-boundaried on the left, so `my_gpui::`
/// does not trip the `gpui::` ban.
fn names_path(code: &str, token: &str) -> bool {
    code.match_indices(token).any(|(at, _)| {
        !code[..at]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric() || c == '_')
    })
}

// The gpui crate is the direct engine dependency because gpui-form derives emit ::gpui:: paths and gpui-auth uses #[gpui::test];
// application code still reaches it only through gpui_kit, and every spelling is policed per line.
#[test]
fn sources_reach_kit_layers_only_through_the_facade() {
    let layer_bans = [
        // (banned path token, remedy)
        ("gpui_platform::", "import gpui_kit::platform"),
        ("gpui_component::", "import gpui_kit::component"),
        ("gpui_kit_assets::", "import gpui_kit::assets"),
    ];
    for (path, content) in app_sources() {
        for (index, raw) in content.lines().enumerate() {
            let code = code_only(raw);
            let statement = code.trim_start();
            let statement = statement
                .strip_prefix("pub ")
                .map_or(statement, str::trim_start);
            let line = index + 1;
            assert!(
                !names_path(&code, "gpui::")
                    && !statement.starts_with("use gpui;")
                    && !statement.starts_with("use gpui as ")
                    && !statement.starts_with("extern crate gpui"),
                "{path}:{line} reaches the gpui crate directly: {raw}; \
                 import from gpui_kit (root glob or named items)"
            );
            for (banned, remedy) in layer_bans {
                assert!(
                    !names_path(&code, banned),
                    "{path}:{line} bypasses the kit facade with `{banned}`; {remedy}"
                );
            }
        }
    }
}
