use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use gpui_starter::manifest::{Manifest, ModuleDef, Tier, parse_manifest};
use gpui_starter::resolve::{platform_allows, preset_requested, resolve};
use gpui_starter::source::glob_match;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn manifest() -> Manifest {
    parse_manifest(read("modules.toml").as_bytes()).expect("modules.toml parses")
}

fn closure(manifest: &Manifest, id: &str) -> BTreeSet<String> {
    resolve(manifest, &BTreeSet::from([id.to_string()]))
        .or_else(|error| match error.message.contains("platform") {
            true => Ok(resolve(manifest, &BTreeSet::new())?),
            false => Err(error),
        })
        .expect("module resolves")
        .resolved
}

fn rust_files(dir: &str, out: &mut Vec<String>) {
    for entry in fs::read_dir(root().join(dir)).expect("source directory") {
        let entry = entry.expect("directory entry");
        let path = format!("{dir}/{}", entry.file_name().to_string_lossy());
        if entry.path().is_dir() {
            rust_files(&path, out);
        } else if path.ends_with(".rs") && !path.ends_with(".test.rs") {
            out.push(path);
        }
    }
}

fn owns(module: &ModuleDef, path: &str) -> bool {
    module.files.iter().any(|glob| glob_match(glob, path))
        && !module.exclude.iter().any(|glob| glob_match(glob, path))
}

fn module_path(file: &str) -> String {
    let path = file.trim_start_matches("src/").trim_end_matches(".rs");
    let path = path.strip_suffix("/mod").unwrap_or(path);
    format!("crate::{}", path.replace('/', "::"))
}

fn reexports() -> Vec<(String, String)> {
    let mut aliases = Vec::new();
    for statement in read("src/lib.rs").split(';') {
        let Some((_, tree)) = statement.split_once("pub use ") else {
            continue;
        };
        let (prefix, names) = match tree.split_once("::{") {
            Some((prefix, names)) => (prefix, names.trim_end_matches('}')),
            None => tree.rsplit_once("::").unwrap_or(("", tree)),
        };
        for name in names.split(',').map(str::trim).filter(|n| !n.is_empty()) {
            let (real, alias) = name.split_once(" as ").unwrap_or((name, name));
            aliases.push((
                format!("crate::{alias}"),
                format!("crate::{prefix}::{real}"),
            ));
        }
    }
    aliases
}

fn item_end(code: &str) -> usize {
    let mut depth = 0usize;
    for (index, byte) in code.bytes().enumerate() {
        match byte {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' if depth == 0 => return index,
            b')' | b']' => depth -= 1,
            b'}' => {
                depth -= 1;
                if depth == 0 && !code[index + 1..].trim_start().starts_with("else") {
                    return index + 1;
                }
            }
            b';' | b',' if depth == 0 => return index + 1,
            _ => {}
        }
    }
    code.len()
}

fn split_gated(code: &str) -> (String, Vec<(&str, &str)>) {
    let mut kept = String::new();
    let mut gated = Vec::new();
    let mut rest = code;
    while let Some(start) = rest.find("#[cfg(") {
        let attribute_end = start + rest[start..].find(']').expect("closed attribute") + 1;
        let attribute = &rest[start..attribute_end];
        kept.push_str(&rest[..start]);
        rest = &rest[attribute_end..];
        let mut features = attribute.split("feature = \"").skip(1);
        if let Some(first) = features.next()
            && !attribute.contains("not(feature")
        {
            let (body, after) = rest.split_at(item_end(rest));
            if features.next().is_none() {
                let name = first.split('"').next().unwrap_or(first);
                gated.push((name, body));
            }
            rest = after;
        }
    }
    kept.push_str(rest);
    (kept, gated)
}

fn crate_paths(code: &str) -> Vec<String> {
    let mut paths = Vec::new();
    for (start, _) in code.match_indices("crate::") {
        let tail = &code[start..];
        let end = tail
            .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == ':'))
            .unwrap_or(tail.len());
        let path = tail[..end].trim_end_matches(':');
        match tail[end..].strip_prefix('{') {
            Some(group) => {
                let group = &group[..group.find(';').unwrap_or(group.len())];
                let names = group.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == ':'));
                for name in names.filter(|n| !n.is_empty()) {
                    paths.push(format!("{path}::{name}"));
                }
            }
            None => paths.push(path.to_string()),
        }
    }
    paths
}

fn uses_crate(code: &str, name: &str) -> bool {
    let path = format!("{}::", name.replace('-', "_"));
    code.match_indices(&path)
        .any(|(at, _)| !code[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == ':'))
}

fn missing(manifest: &Manifest, id: &str, code: &str, context: &Context) -> Vec<String> {
    let available = closure(manifest, id);
    let crates: BTreeSet<&str> = available
        .iter()
        .flat_map(|id| &manifest.modules[id].deps)
        .map(|dep| dep.name.as_str())
        .collect();
    let mut found = Vec::new();
    for mut path in crate_paths(code) {
        for (alias, real) in &context.aliases {
            if let Some(tail) = path.strip_prefix(alias.as_str())
                && (tail.is_empty() || tail.starts_with("::"))
            {
                path = format!("{real}{tail}");
            }
        }
        let mut prefix = path.as_str();
        loop {
            if let Some(owner) = context.owners.get(prefix) {
                if !available.contains(owner) {
                    found.push(format!("module {owner}"));
                }
                break;
            }
            let Some((parent, _)) = prefix.rsplit_once("::") else {
                break;
            };
            prefix = parent;
        }
    }
    for dep in manifest.modules.values().flat_map(|m| &m.deps) {
        if !crates.contains(dep.name.as_str()) && uses_crate(code, &dep.name) {
            found.push(format!("crate {}", dep.name));
        }
    }
    found
}

struct Context {
    owners: BTreeMap<String, String>,
    aliases: Vec<(String, String)>,
}

#[test]
fn module_code_only_uses_what_it_requires() {
    let manifest = manifest();
    let mut files = Vec::new();
    rust_files("src", &mut files);
    let context = Context {
        owners: files
            .iter()
            .filter_map(|file| {
                let owner = manifest.modules.values().find(|m| owns(m, file))?;
                Some((module_path(file), owner.id.clone()))
            })
            .collect(),
        aliases: reexports(),
    };
    let mut problems = BTreeSet::new();
    for file in &files {
        let source = read(file);
        let (ungated, gated) = split_gated(&source);
        let owner = manifest.modules.values().find(|m| owns(m, file));
        if let Some(module) = owner.filter(|m| m.tier != Tier::Core) {
            for need in missing(&manifest, &module.id, &ungated, &context) {
                problems.insert(format!("{}: {file} uses {need}", module.id));
            }
        }
        for (feature, body) in gated {
            let module = manifest
                .modules
                .values()
                .find(|m| m.feature.as_deref() == Some(feature) && m.tier != Tier::Core);
            let Some(module) = module else {
                continue;
            };
            for need in missing(&manifest, &module.id, &split_gated(body).0, &context) {
                problems.insert(format!("{}: {file} uses {need}", module.id));
            }
        }
    }
    assert!(problems.is_empty(), "missing requires: {problems:#?}");
}

#[test]
fn root_features_enable_what_modules_require() {
    let manifest = manifest();
    let cargo: toml::Value = toml::from_str(&read("Cargo.toml")).expect("Cargo.toml parses");
    let features = cargo["features"].as_table().expect("features table");
    let enabled_by = |feature: &str| {
        let mut seen = BTreeSet::new();
        let mut queue = vec![feature.to_string()];
        while let Some(next) = queue.pop() {
            if seen.insert(next.clone())
                && let Some(values) = features.get(&next).and_then(|v| v.as_array())
            {
                queue.extend(values.iter().filter_map(|v| v.as_str()).map(String::from));
            }
        }
        seen
    };
    let mut problems = BTreeSet::new();
    for module in manifest.modules.values().filter(|m| m.tier != Tier::Core) {
        let Some(feature) = module.feature.as_deref() else {
            continue;
        };
        let enabled = enabled_by(feature);
        for required in &module.requires {
            let needed = manifest.modules[required].feature.as_deref();
            if let Some(needed) = needed.filter(|needed| !enabled.contains(*needed)) {
                problems.insert(format!("{feature} does not enable {needed}"));
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn query_devtools_pulls_in_the_query_playground() {
    let resolved = closure(&manifest(), "query-devtools-v2");
    for id in ["query-playground", "gpui-query"] {
        assert!(resolved.contains(id), "{id} missing from {resolved:?}");
    }
}

#[test]
fn every_optional_module_is_listed_once_after_the_ones_it_needs() {
    let manifest = manifest();
    let mut listed = BTreeSet::new();
    for group in manifest.groups() {
        assert_ne!(group.title, "Other", "{:?}", group.modules);
        for module in group.modules {
            for required in &module.requires {
                let same_group = manifest.modules[required].group == module.group;
                assert!(
                    !same_group || listed.contains(required.as_str()),
                    "{} is listed before {required}",
                    module.id
                );
            }
            assert!(listed.insert(module.id.as_str()), "{} twice", module.id);
        }
    }
    let optional = manifest.modules.values().filter(|m| m.tier != Tier::Core);
    assert!(optional.map(|m| m.id.as_str()).eq(listed));
}

fn assert_disjoint<'a>(
    manifest: &'a Manifest,
    label: &str,
    keys: impl Fn(&'a ModuleDef) -> Vec<&'a str>,
) {
    let mut seen: BTreeMap<&'a str, &'a str> = BTreeMap::new();
    for module in manifest.modules.values() {
        for key in keys(module) {
            if let Some(other) = seen.insert(key, module.id.as_str()) {
                panic!("duplicate {label} {key:?} in {other} and {}", module.id);
            }
        }
    }
}

#[test]
fn catalog_requires_graph_is_acyclic_and_references_are_valid() {
    let manifest = manifest();
    let mut visiting = BTreeSet::new();
    let mut visited = BTreeSet::new();

    fn visit<'a>(
        manifest: &'a Manifest,
        id: &'a str,
        visiting: &mut BTreeSet<&'a str>,
        visited: &mut BTreeSet<&'a str>,
    ) {
        if visited.contains(id) {
            return;
        }
        assert!(visiting.insert(id), "requires cycle involving {id}");
        let module = &manifest.modules[id];
        for required in &module.requires {
            assert!(
                manifest.modules.contains_key(required),
                "{id} requires unknown module {required}"
            );
            visit(manifest, required, visiting, visited);
        }
        for conflict in &module.conflicts {
            assert_ne!(conflict, id, "{id} conflicts with itself");
            assert!(
                manifest.modules.contains_key(conflict),
                "{id} conflicts with unknown module {conflict}"
            );
        }
        visiting.remove(id);
        visited.insert(id);
    }

    for id in manifest.modules.keys() {
        visit(&manifest, id, &mut visiting, &mut visited);
    }
}

#[test]
fn catalog_presets_satisfy_core_closure_conflict_and_chain_invariants() {
    let manifest = manifest();
    let core = manifest.core_ids();
    let minimal_req = preset_requested(&manifest, "minimal").expect("minimal preset");
    let standard_req = preset_requested(&manifest, "standard").expect("standard preset");
    let full_req = preset_requested(&manifest, "full").expect("full preset");

    let minimal = resolve(&manifest, &minimal_req)
        .expect("minimal resolves")
        .resolved;
    let standard = resolve(&manifest, &standard_req)
        .expect("standard resolves")
        .resolved;
    let full = resolve(&manifest, &full_req)
        .expect("full resolves")
        .resolved;

    assert_eq!(minimal_req, core);
    assert_eq!(standard_req, manifest.standard_ids());
    assert_eq!(full_req, manifest.all_ids());
    assert!(minimal_req.is_subset(&standard_req));
    assert!(standard_req.is_subset(&full_req));
    assert!(minimal.is_subset(&standard));
    assert!(standard.is_subset(&full));
    assert_eq!(full, manifest.all_ids());

    for (name, requested, resolved) in [
        ("minimal", &minimal_req, &minimal),
        ("standard", &standard_req, &standard),
        ("full", &full_req, &full),
    ] {
        assert!(core.is_subset(requested), "{name} requested missing core");
        assert!(core.is_subset(resolved), "{name} resolved missing core");
        for id in resolved {
            let module = &manifest.modules[id];
            for required in &module.requires {
                assert!(
                    resolved.contains(required),
                    "{name}: {id} requires {required}, missing from resolved set"
                );
            }
            for conflict in &module.conflicts {
                assert!(
                    !resolved.contains(conflict),
                    "{name}: {id} conflicts with {conflict}"
                );
            }
        }
    }
}

#[test]
fn catalog_ownership_fields_are_disjoint() {
    let manifest = manifest();
    assert_disjoint(&manifest, "host", |m| {
        m.pages.iter().map(|p| p.host.as_str()).collect()
    });
    assert_disjoint(&manifest, "variant", |m| {
        m.pages.iter().map(|p| p.variant.as_str()).collect()
    });
    assert_disjoint(&manifest, "command", |m| {
        m.commands.iter().map(|c| c.id.as_str()).collect()
    });
    assert_disjoint(&manifest, "title_key", |m| {
        m.pages.iter().map(|p| p.title_key.as_str()).collect()
    });
    assert_disjoint(&manifest, "migration", |m| {
        m.migrations
            .iter()
            .map(|mig| mig.version.as_str())
            .collect()
    });
    assert_disjoint(&manifest, "server", |m| {
        m.server.iter().map(|s| s.crate_name.as_str()).collect()
    });
    assert_disjoint(&manifest, "locale", |m| {
        m.locales.iter().map(String::as_str).collect()
    });
    assert_disjoint(&manifest, "asset", |m| {
        m.assets.iter().map(String::as_str).collect()
    });
}

#[test]
fn minimal_preset_is_wasm_runnable() {
    let manifest = manifest();
    let minimal_req = preset_requested(&manifest, "minimal").expect("minimal preset");
    let minimal = resolve(&manifest, &minimal_req)
        .expect("minimal resolves")
        .resolved;
    for id in &minimal {
        let module = &manifest.modules[id];
        assert!(
            platform_allows(&module.platforms, "wasm"),
            "minimal module {id} is not wasm-runnable: {:?}",
            module.platforms
        );
    }
}

#[test]
fn catalog_platforms_use_known_vocabulary() {
    let manifest = manifest();
    const ALLOWED: &[&str] = &[
        "any",
        "*",
        "all",
        "wasm",
        "web",
        "wasm-only",
        "wasm-stub",
        "native",
        "desktop",
        "native-only",
        "not-wasm",
        "not-web",
    ];
    for module in manifest.modules.values() {
        for raw in &module.platforms {
            let entry = raw.trim().to_ascii_lowercase();
            let entry = entry.strip_prefix('!').unwrap_or(&entry);
            assert!(
                ALLOWED.contains(&entry),
                "module {} has unknown platform entry {raw:?}",
                module.id
            );
        }
    }
}

#[test]
fn a_module_entry_that_is_not_a_table_is_an_error() {
    let text = "[module]\nstray = \"x\"\n";
    let error = parse_manifest(text.as_bytes()).expect_err("a scalar module entry");
    assert!(error.message.contains("module.stray"), "{}", error.message);
}
