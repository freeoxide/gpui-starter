use std::collections::{BTreeMap, BTreeSet};

use crate::error::{GenError, GenResult};
use crate::icon::{AppIcon, ICON_DIR};
use crate::identity::Identity;
use crate::manifest::{DepDef, Manifest, MigrationDef, ModuleDef};
use crate::source::{FoundDep, Source, glob_match};

#[derive(Debug, Clone)]
pub struct RenderedFile {
    pub path: String,
    pub owner: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct ProjectMeta {
    pub name: String,
    pub slug: String,
    pub crate_name: String,
    pub app_id: String,
    pub icon: Option<AppIcon>,
    pub preset: String,
}

const ALWAYS_GENERATED_PATHS: &[&str] = &[
    "Cargo.toml",
    "Cargo.lock",
    "README.md",
    "justfile",
    ".gitignore",
    "modules.toml",
];

const CARGO_CONFIG_PATH: &str = ".cargo/config.toml";
const CARGO_CONFIG: &str = "# why: the kit's first debug-build frame overflows the 2 MiB default test-thread stack.\n[env]\nRUST_MIN_STACK = \"8388608\"\n";

const MACOS_SCRIPT: &str = "scripts/macos-dev-app.sh";
const LINUX_SCRIPT: &str = "scripts/linux-install.sh";

const FALLBACK_WIRING_PATHS: &[&str] = &[
    "src/shell/page.rs",
    "src/shell/registry.rs",
    "src/services/command_table.rs",
    "src/app/module_init.rs",
    "src/features/pages/mod.rs",
    "src/state/migrations.rs",
];

fn is_always_generated(path: &str) -> bool {
    if ALWAYS_GENERATED_PATHS.contains(&path) {
        return true;
    }
    if path.starts_with("locales/") && (path.ends_with(".yml") || path.ends_with(".yaml")) {
        return true;
    }
    false
}

pub fn is_cfg_driven(source: &dyn Source) -> bool {
    source
        .read_file("src/shell/page.rs")
        .ok()
        .flatten()
        .map(|bytes| String::from_utf8_lossy(&bytes).contains("#[cfg(feature"))
        .unwrap_or(false)
}

fn fallback_render_set(source: &dyn Source, _listing: &[String]) -> BTreeSet<String> {
    let cfg_driven = is_cfg_driven(source);
    if cfg_driven {
        return BTreeSet::new();
    }
    FALLBACK_WIRING_PATHS
        .iter()
        .map(|path| path.to_string())
        .collect()
}

pub fn rust_str(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{{{:x}}}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn toml_str(value: &str) -> String {
    rust_str(value)
}

pub fn toml_key(key: &str) -> String {
    if !key.is_empty()
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        key.to_string()
    } else {
        toml_str(key)
    }
}

pub fn toml_inline(value: &toml::Value) -> String {
    match value {
        toml::Value::String(s) => toml_str(s),
        toml::Value::Integer(i) => i.to_string(),
        toml::Value::Float(f) => {
            if f.fract() == 0.0 && f.is_finite() {
                format!("{f:.1}")
            } else {
                f.to_string()
            }
        }
        toml::Value::Boolean(b) => b.to_string(),
        toml::Value::Datetime(d) => toml_str(&d.to_string()),
        toml::Value::Array(items) => {
            let inner: Vec<String> = items.iter().map(toml_inline).collect();
            format!("[{}]", inner.join(", "))
        }
        toml::Value::Table(table) => {
            let inner: Vec<String> = table
                .iter()
                .map(|(k, v)| format!("{} = {}", toml_key(k), toml_inline(v)))
                .collect();
            format!("{{ {} }}", inner.join(", "))
        }
    }
}

fn wildcard_match(pattern: &str, value: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let v: Vec<char> = value.chars().collect();
    wildcard_inner(&p, &v)
}

fn wildcard_inner(pattern: &[char], value: &[char]) -> bool {
    let (mut p, mut v) = (0usize, 0usize);
    let mut star: Option<usize> = None;
    let mut mark = 0usize;
    while v < value.len() {
        if p < pattern.len() && (pattern[p] == '?' || pattern[p] == value[v]) {
            p += 1;
            v += 1;
        } else if p < pattern.len() && pattern[p] == '*' {
            star = Some(p);
            mark = v;
            p += 1;
        } else if let Some(star_index) = star {
            p = star_index + 1;
            mark += 1;
            v = mark;
        } else {
            return false;
        }
    }
    while p < pattern.len() && pattern[p] == '*' {
        p += 1;
    }
    p == pattern.len()
}

fn server_dirs(module: &ModuleDef, listing: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let Some(server) = &module.server else {
        return out;
    };
    let protocol = server.protocol.clone().or_else(|| {
        server
            .crate_name
            .strip_suffix("-server")
            .map(|prefix| format!("{prefix}-protocol"))
    });
    for dir in [Some(server.crate_name.clone()), protocol]
        .into_iter()
        .flatten()
    {
        let plain = format!("{dir}/");
        let demo = format!("demo/{dir}/");
        if listing.iter().any(|p| p.starts_with(&demo)) {
            out.push(format!("demo/{dir}"));
        } else if listing.iter().any(|p| p.starts_with(&plain)) {
            out.push(dir);
        }
    }
    out
}

fn module_copy_patterns(module: &ModuleDef) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    out.extend(module.files.iter().cloned());
    out.extend(module.tests.iter().cloned());
    out.extend(module.assets.iter().cloned());
    for migration in &module.migrations {
        if let Some(file) = &migration.file {
            out.push(file.clone());
        }
    }
    out
}

fn matched_for_patterns(
    patterns: &[String],
    excludes: &[String],
    listing: &[String],
) -> Vec<String> {
    let mut out: BTreeSet<String> = BTreeSet::new();
    for path in listing {
        if excludes.iter().any(|pattern| glob_match(pattern, path)) {
            continue;
        }
        if patterns.iter().any(|pattern| glob_match(pattern, path)) {
            out.insert(path.clone());
        }
    }
    out.into_iter().collect()
}

fn vendored_dir_of(path: &str) -> Option<String> {
    let parts: Vec<&str> = path.split('/').collect();
    if parts.len() >= 2 && parts[0] == "crates" {
        return Some(format!("crates/{}", parts[1]));
    }
    if parts.len() >= 3 && parts[0] == "demo" && parts[1].starts_with("collab-") {
        return Some(format!("demo/{}", parts[1]));
    }
    if parts.len() >= 2
        && (parts[0].starts_with("collab-")
            || parts[0].ends_with("-server")
            || parts[0].ends_with("-protocol"))
    {
        return Some(parts[0].to_string());
    }
    None
}

fn basename(path: &str) -> String {
    path.rsplit('/').next().unwrap_or(path).to_string()
}

struct ResolvedDep {
    name: String,
    spec: toml::Value,
    target: Option<String>,
}

fn lookup_dep(
    specs: &BTreeMap<String, Vec<FoundDep>>,
    name: &str,
    target: &Option<String>,
    module_id: &str,
) -> GenResult<FoundDep> {
    let candidates = specs.get(name).ok_or_else(|| {
        GenError::resolution(format!("module {module_id}: unknown dependency pin {name}"))
    })?;
    if let Some(found) = candidates.iter().find(|c| &c.target == target) {
        return Ok(found.clone());
    }
    if let Some(found) = candidates.iter().find(|c| c.target.is_none()) {
        return Ok(found.clone());
    }
    Ok(candidates[0].clone())
}

fn path_spec(path: &str) -> toml::Value {
    let mut table = toml::value::Table::new();
    table.insert("path".to_string(), toml::Value::String(path.to_string()));
    toml::Value::Table(table)
}

fn insert_dep(
    deps: &mut BTreeMap<(String, Option<String>), ResolvedDep>,
    module_id: &str,
    name: String,
    target: Option<String>,
    spec: toml::Value,
) -> GenResult<()> {
    let key = (name.clone(), target.clone());
    match deps.get(&key) {
        Some(existing) if toml_inline(&existing.spec) != toml_inline(&spec) => {
            Err(GenError::resolution(format!(
                "conflicting dependency specs for {name} in module {module_id}"
            )))
        }
        Some(_) => Ok(()),
        None => {
            deps.insert(key, ResolvedDep { name, spec, target });
            Ok(())
        }
    }
}

fn declarations(
    document: &toml::Value,
    specs: &BTreeMap<String, Vec<FoundDep>>,
    dep: &DepDef,
    module_id: &str,
) -> GenResult<Vec<FoundDep>> {
    let shared = lookup_dep(specs, &dep.name, &dep.target, module_id)?;
    if dep.target.is_some() {
        return Ok(vec![FoundDep {
            target: shared.target.or_else(|| dep.target.clone()),
            ..shared
        }]);
    }
    let per_target = specs[&dep.name]
        .iter()
        .filter(|found| found.target.is_some())
        .map(|found| FoundDep {
            spec: resolve_workspace_spec(document, &dep.name, &found.spec),
            ..found.clone()
        });
    Ok(Some(shared)
        .filter(|found| found.target.is_none())
        .into_iter()
        .chain(per_target)
        .collect())
}

fn collect_workspace_refs(value: &toml::Value, out: &mut BTreeSet<String>) {
    let Some(root) = value.as_table() else { return };
    let scan = |table: &toml::value::Table, out: &mut BTreeSet<String>| {
        for (name, spec) in table.iter() {
            if let Some(flag) = spec.get("workspace").and_then(|v| v.as_bool())
                && flag
            {
                out.insert(name.clone());
            }
        }
    };
    if let Some(deps) = root.get("dependencies").and_then(|v| v.as_table()) {
        scan(deps, out);
    }
    if let Some(deps) = root.get("dev-dependencies").and_then(|v| v.as_table()) {
        scan(deps, out);
    }
    if let Some(targets) = root.get("target").and_then(|v| v.as_table()) {
        for (_, cfg_value) in targets.iter() {
            for key in ["dependencies", "dev-dependencies"] {
                if let Some(deps) = cfg_value.get(key).and_then(|v| v.as_table()) {
                    scan(deps, out);
                }
            }
        }
    }
}

fn with_dep_features(spec: toml::Value, features: &BTreeSet<String>) -> toml::Value {
    if features.is_empty() {
        return spec;
    }
    let mut table = match spec {
        toml::Value::Table(existing) => existing,
        toml::Value::String(version) => {
            let mut table = toml::value::Table::new();
            table.insert("version".to_string(), toml::Value::String(version));
            table
        }
        other => {
            let mut table = toml::value::Table::new();
            table.insert("version".to_string(), other);
            table
        }
    };
    let mut merged: Vec<String> = Vec::new();
    if let Some(toml::Value::Array(items)) = table.get("features") {
        for item in items {
            if let Some(text) = item.as_str()
                && !merged.contains(&text.to_string())
            {
                merged.push(text.to_string());
            }
        }
    }
    for feature in features {
        if !merged.contains(feature) {
            merged.push(feature.clone());
        }
    }
    table.insert(
        "features".to_string(),
        toml::Value::Array(merged.into_iter().map(toml::Value::String).collect()),
    );
    toml::Value::Table(table)
}

fn render_cargo(
    manifest: &Manifest,
    source: &dyn Source,
    meta: &ProjectMeta,
    resolved: &BTreeSet<String>,
    vendored_dirs: &BTreeSet<String>,
    files: &BTreeMap<String, RenderedFile>,
    warnings: &mut Vec<String>,
) -> GenResult<String> {
    let specs = source.dep_specs()?;
    let source_manifest = read_source_manifest(source)?;
    let vendored_names: BTreeMap<String, String> = vendored_dirs
        .iter()
        .map(|dir| (basename(dir), dir.clone()))
        .collect();
    let no_features = BTreeSet::new();
    let mut deps: BTreeMap<(String, Option<String>), ResolvedDep> = BTreeMap::new();
    let mut feature_deps: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut dep_feature_union: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for module in manifest.sorted_modules() {
        if !resolved.contains(&module.id) {
            continue;
        }
        for entry in &module.dep_features {
            match entry.split_once('/') {
                Some((krate, feature)) if !krate.is_empty() && !feature.is_empty() => {
                    dep_feature_union
                        .entry(krate.to_string())
                        .or_default()
                        .insert(feature.to_string());
                }
                _ => warnings.push(format!(
                    "module {}: malformed dep_feature {entry}",
                    module.id
                )),
            }
        }
    }
    for module in manifest.sorted_modules() {
        if !resolved.contains(&module.id) {
            continue;
        }
        for dep in &module.deps {
            let declared = match (vendored_names.get(&dep.name), &dep.spec) {
                (Some(path), _) => vec![FoundDep {
                    name: dep.name.clone(),
                    spec: path_spec(path),
                    target: None,
                }],
                (None, Some(inline)) => vec![FoundDep {
                    name: dep.name.clone(),
                    spec: inline.clone(),
                    target: dep.target.clone(),
                }],
                (None, None) => declarations(&source_manifest, &specs, dep, &module.id)?,
            };
            let wanted = dep_feature_union.get(&dep.name).unwrap_or(&no_features);
            for found in declared {
                let spec = with_dep_features(found.spec, wanted);
                if spec.get("optional").and_then(|v| v.as_bool()) == Some(true) {
                    for feature in module.feature.iter().chain(&module.optional_features) {
                        feature_deps
                            .entry(feature.clone())
                            .or_default()
                            .insert(format!("dep:{}", dep.name));
                    }
                }
                insert_dep(&mut deps, &module.id, found.name, found.target, spec)?;
            }
        }
    }
    for implicit in ["gpui", "gpui-kit"] {
        if !deps.keys().any(|(name, _)| name == implicit) {
            let found = lookup_dep(&specs, implicit, &None, "core")?;
            let empty_features: BTreeSet<String> = BTreeSet::new();
            let spec = with_dep_features(
                found.spec.clone(),
                dep_feature_union.get(implicit).unwrap_or(&empty_features),
            );
            deps.insert(
                (implicit.to_string(), found.target.clone()),
                ResolvedDep {
                    name: implicit.to_string(),
                    spec,
                    target: found.target.clone(),
                },
            );
        }
    }
    let resolved_dep_names: BTreeSet<String> = deps.keys().map(|(name, _)| name.clone()).collect();
    for (krate, features) in &dep_feature_union {
        if !resolved_dep_names.contains(krate) {
            warnings.push(format!(
                "dep features {krate}/{} have no matching dependency in the selected set",
                features.iter().cloned().collect::<Vec<_>>().join(",")
            ));
        }
    }
    let mut workspace_refs: BTreeSet<String> = BTreeSet::new();
    for dir in vendored_dirs {
        if let Some(bytes) = source.read_file(&format!("{dir}/Cargo.toml"))? {
            let text = std::str::from_utf8(&bytes)
                .map_err(|e| GenError::usage(format!("parse {dir}/Cargo.toml: {e}")))?;
            let value: toml::Value = toml::from_str(text)
                .map_err(|e| GenError::usage(format!("parse {dir}/Cargo.toml: {e}")))?;
            collect_workspace_refs(&value, &mut workspace_refs);
        }
    }
    let mut out = String::new();
    out.push_str("[workspace]\n");
    if !vendored_dirs.is_empty() {
        let members: Vec<String> = vendored_dirs.iter().map(|d| toml_str(d)).collect();
        out.push_str(&format!("members = [{}]\n", members.join(", ")));
    }
    out.push('\n');
    out.push_str("[package]\n");
    out.push_str(&format!("name = {}\n", toml_str(&meta.crate_name)));
    out.push_str("version = \"0.1.0\"\n");
    out.push_str("edition = \"2024\"\n");
    out.push_str("publish = false\n");
    out.push_str(&format!(
        "description = {}\n",
        toml_str(&format!("{} generated by gpui-starter", meta.name))
    ));
    out.push_str("license = \"MIT\"\n\n");
    let mut features: BTreeSet<String> = BTreeSet::new();
    for id in resolved {
        if let Some(module) = manifest.modules.get(id) {
            if let Some(feature) = &module.feature {
                features.insert(feature.clone());
            }
            for feature in &module.optional_features {
                features.insert(feature.clone());
            }
        }
    }
    for module in manifest.sorted_modules() {
        if !resolved.contains(&module.id) {
            continue;
        }
        let Some(feature) = &module.feature else {
            continue;
        };
        for required in &module.requires {
            if let Some(required_module) = manifest.modules.get(required)
                && let Some(required_feature) = &required_module.feature
            {
                feature_deps
                    .entry(feature.clone())
                    .or_default()
                    .insert(required_feature.clone());
            }
        }
    }
    out.push_str("[features]\n");
    let default_features: Vec<String> = features.iter().map(|f| toml_str(f)).collect();
    out.push_str(&format!("default = [{}]\n", default_features.join(", ")));
    for feature in &features {
        let mut values: Vec<String> = Vec::new();
        if let Some(extra) = feature_deps.get(feature) {
            values.extend(extra.iter().map(|v| toml_str(v)));
        }
        out.push_str(&format!(
            "{} = [{}]\n",
            toml_key(feature),
            values.join(", ")
        ));
    }
    out.push('\n');
    out.push_str(&render_check_cfg(&source_manifest, &features));
    if !workspace_refs.is_empty() {
        out.push_str("[workspace.dependencies]\n");
        for name in &workspace_refs {
            let found = lookup_dep(&specs, name, &None, "workspace")?;
            out.push_str(&format!(
                "{} = {}\n",
                toml_key(name),
                toml_inline(&found.spec)
            ));
        }
        out.push('\n');
    }
    out.push_str("[dependencies]\n");
    let mut plain: Vec<&ResolvedDep> = deps.values().filter(|d| d.target.is_none()).collect();
    plain.sort_by(|a, b| a.name.cmp(&b.name));
    for dep in plain {
        out.push_str(&format!(
            "{} = {}\n",
            toml_key(&dep.name),
            toml_inline(&dep.spec)
        ));
    }
    let mut targets: BTreeSet<String> = BTreeSet::new();
    for dep in deps.values() {
        if let Some(target) = &dep.target {
            targets.insert(target.clone());
        }
    }
    for target in &targets {
        out.push_str(&format!(
            "\n[target.'{}'.dependencies]\n",
            target.replace('\'', "")
        ));
        let mut group: Vec<&ResolvedDep> = deps
            .values()
            .filter(|d| d.target.as_ref() == Some(target))
            .collect();
        group.sort_by(|a, b| a.name.cmp(&b.name));
        for dep in group {
            out.push_str(&format!(
                "{} = {}\n",
                toml_key(&dep.name),
                toml_inline(&dep.spec)
            ));
        }
    }
    out.push_str(&render_dev_deps(
        &source_manifest,
        &resolved_dep_names,
        files,
    ));
    out.push_str(&render_build_deps(&source_manifest));
    if features.contains("gpui-query") {
        let mut patched = false;
        if let Some(bytes) = source.read_file("Cargo.toml")?
            && let Ok(document) = toml::from_str::<toml::Value>(&String::from_utf8_lossy(&bytes))
            && let Some(patch) = document
                .get("patch")
                .and_then(|value| value.get("crates-io"))
                .and_then(|value| value.get("gpui-query"))
        {
            out.push_str("\n[patch.crates-io]\n");
            out.push_str(&format!("gpui-query = {}\n", toml_inline(patch)));
            patched = true;
        }
        if !patched {
            warnings.push("gpui-query selected but the source Cargo.toml has no patch".to_string());
        }
    }
    Ok(out)
}

fn read_source_manifest(source: &dyn Source) -> GenResult<toml::Value> {
    let Some(bytes) = source.read_file("Cargo.toml")? else {
        return Ok(toml::Value::Table(toml::value::Table::new()));
    };
    toml::from_str(&String::from_utf8_lossy(&bytes))
        .map_err(|e| GenError::usage(format!("parse Cargo.toml: {e}")))
}

fn render_check_cfg(document: &toml::Value, features: &BTreeSet<String>) -> String {
    let unselected: Vec<String> = document
        .get("features")
        .and_then(|value| value.as_table())
        .into_iter()
        .flat_map(|table| table.keys())
        .filter(|name| *name != "default" && !features.contains(*name))
        .map(|name| toml_str(name))
        .collect();
    if unselected.is_empty() {
        return String::new();
    }
    let check = format!("cfg(feature, values({}))", unselected.join(", "));
    format!(
        "[lints.rust]\nunexpected_cfgs = {{ level = \"warn\", check-cfg = [{}] }}\n\n",
        toml_str(&check)
    )
}

fn dependency_tables<'a>(
    document: &'a toml::Value,
    kind: &str,
) -> Vec<(String, &'a toml::value::Table)> {
    let mut tables = Vec::new();
    if let Some(deps) = document.get(kind).and_then(|value| value.as_table()) {
        tables.push((kind.to_string(), deps));
    }
    if let Some(targets) = document.get("target").and_then(|value| value.as_table()) {
        for (target, value) in targets {
            if let Some(deps) = value.get(kind).and_then(|value| value.as_table()) {
                tables.push((
                    format!("target.'{}'.{kind}", target.replace('\'', "")),
                    deps,
                ));
            }
        }
    }
    tables
}

fn resolve_workspace_spec(document: &toml::Value, name: &str, spec: &toml::Value) -> toml::Value {
    if spec.get("workspace").and_then(|value| value.as_bool()) != Some(true) {
        return spec.clone();
    }
    let Some(shared) = document
        .get("workspace")
        .and_then(|value| value.get("dependencies"))
        .and_then(|value| value.get(name))
    else {
        return spec.clone();
    };
    let features: BTreeSet<String> = spec
        .get("features")
        .and_then(|value| value.as_array())
        .into_iter()
        .flatten()
        .filter_map(|value| value.as_str().map(str::to_string))
        .collect();
    with_dep_features(shared.clone(), &features)
}

fn mentions_crate(files: &BTreeMap<String, RenderedFile>, name: &str) -> bool {
    let path_prefix = format!("{}::", name.replace('-', "_"));
    files
        .values()
        .filter(|file| file.path.ends_with(".rs") && vendored_dir_of(&file.path).is_none())
        .any(|file| String::from_utf8_lossy(&file.bytes).contains(&path_prefix))
}

fn render_dev_deps(
    document: &toml::Value,
    selected: &BTreeSet<String>,
    files: &BTreeMap<String, RenderedFile>,
) -> String {
    let mut out = String::new();
    for (header, deps) in dependency_tables(document, "dev-dependencies") {
        let lines: String = deps
            .iter()
            .filter(|(name, _)| selected.contains(*name) || mentions_crate(files, name))
            .map(|(name, spec)| {
                format!(
                    "{} = {}\n",
                    toml_key(name),
                    toml_inline(&resolve_workspace_spec(document, name, spec))
                )
            })
            .collect();
        if !lines.is_empty() {
            out.push_str(&format!("\n[{header}]\n{lines}"));
        }
    }
    out
}

fn render_build_deps(document: &toml::Value) -> String {
    let mut out = String::new();
    for (header, deps) in dependency_tables(document, "build-dependencies") {
        out.push_str(&format!("\n[{header}]\n"));
        for (name, spec) in deps {
            out.push_str(&format!("{} = {}\n", toml_key(name), toml_inline(spec)));
        }
    }
    out
}

fn selected_pages<'a>(
    manifest: &'a Manifest,
    resolved: &BTreeSet<String>,
) -> Vec<(&'a ModuleDef, &'a crate::manifest::PageDef)> {
    let mut out = Vec::new();
    for module in manifest.sorted_modules() {
        if !resolved.contains(&module.id) {
            continue;
        }
        for page in &module.pages {
            out.push((module, page));
        }
    }
    out
}

fn render_page_rs(manifest: &Manifest, resolved: &BTreeSet<String>) -> String {
    let pages = selected_pages(manifest, resolved);
    let mut out = String::new();
    out.push_str(
        "use gpui_kit::component::IconName;
",
    );
    out.push_str(
        "use serde::{Deserialize, Serialize};

",
    );
    out.push_str(
        "#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
",
    );
    out.push_str(
        "pub enum Page {
",
    );
    for (_, page) in &pages {
        out.push_str(&format!(
            "    {},
",
            page.variant
        ));
    }
    out.push_str(
        "}

",
    );
    out.push_str(
        "impl Page {
",
    );
    out.push_str(
        "    pub fn title(&self) -> &'static str {
        match self {
",
    );
    for (_, page) in &pages {
        out.push_str(&format!(
            "            Page::{} => {},
",
            page.variant,
            rust_str(&page.title)
        ));
    }
    out.push_str(
        "        }
    }

",
    );
    out.push_str(
        "    pub const fn title_key(self) -> &'static str {
        match self {
",
    );
    for (_, page) in &pages {
        out.push_str(&format!(
            "            Page::{} => {},
",
            page.variant,
            rust_str(&page.title_key)
        ));
    }
    out.push_str(
        "        }
    }

",
    );
    out.push_str(
        "    pub fn localized_title(&self) -> String {
        crate::i18n::localize(self.title_key())
    }

",
    );
    out.push_str(
        "    pub const fn host(self) -> &'static str {
        match self {
",
    );
    for (_, page) in &pages {
        out.push_str(&format!(
            "            Page::{} => {},
",
            page.variant,
            rust_str(&page.host)
        ));
    }
    out.push_str(
        "        }
    }

",
    );
    out.push_str(
        "    pub fn from_host(host: &str) -> Option<Self> {
        Self::all().iter().copied().find(|page| page.host() == host)
    }

",
    );
    out.push_str(
        "    pub fn icon(&self) -> IconName {
        match self {
",
    );
    for (_, page) in &pages {
        out.push_str(&format!(
            "            Page::{} => IconName::{},
",
            page.variant, page.icon
        ));
    }
    out.push_str(
        "        }
    }

",
    );
    out.push_str(
        "    pub fn all() -> &'static [Page] {
        &[
",
    );
    for (_, page) in &pages {
        out.push_str(&format!(
            "            Page::{},
",
            page.variant
        ));
    }
    out.push_str(
        "        ]
    }
",
    );
    out.push_str(
        "}
",
    );
    out
}

fn page_module_path(module: &ModuleDef, listing: &[String]) -> Option<String> {
    for pattern in &module.files {
        if let Some(rest) = pattern.strip_prefix("src/features/pages/") {
            let first = rest.split('/').next().unwrap_or(rest);
            let candidate = first.strip_suffix(".rs").unwrap_or(first).to_string();
            let file_path = format!("src/features/pages/{candidate}.rs");
            let dir_prefix = format!("src/features/pages/{candidate}/");
            if listing
                .iter()
                .any(|path| path == &file_path || path.starts_with(&dir_prefix))
            {
                return Some(candidate);
            }
        }
    }
    None
}

fn ctor_type_name(ctor: &str) -> String {
    let head = ctor.split('(').next().unwrap_or(ctor).trim();
    let segments: Vec<&str> = head
        .split("::")
        .filter(|segment| !segment.is_empty())
        .collect();
    if segments.len() >= 2 && segments[segments.len() - 1] == "new" {
        segments[segments.len() - 2].to_string()
    } else if let Some(last) = segments.last() {
        last.to_string()
    } else {
        ctor.to_string()
    }
}

fn extra_page_imports(
    manifest: &Manifest,
    resolved: &BTreeSet<String>,
    listing: &[String],
) -> Vec<String> {
    let mut out: BTreeSet<String> = BTreeSet::new();
    for module in manifest.sorted_modules() {
        if !resolved.contains(&module.id) || module.pages.is_empty() {
            continue;
        }
        let located = module
            .pages
            .iter()
            .any(|_| page_module_path(module, listing).is_some());
        if located {
            continue;
        }
        for pattern in &module.files {
            if pattern.starts_with("src/gallery/") {
                out.insert("use crate::gallery::*;".to_string());
            } else if let Some(rest) = pattern.strip_prefix("src/features/") {
                let segment = rest.split('/').next().unwrap_or(rest);
                let segment = segment.strip_suffix(".rs").unwrap_or(segment);
                if segment != "pages" && !segment.is_empty() {
                    out.insert(format!("use crate::features::{segment}::*;"));
                }
            }
        }
    }
    out.into_iter().collect()
}

fn render_registry_rs(
    manifest: &Manifest,
    resolved: &BTreeSet<String>,
    listing: &[String],
) -> String {
    let pages = selected_pages(manifest, resolved);
    let mut out = String::new();
    out.push_str(
        "use gpui::{AnyView, App, Window};

",
    );
    out.push_str(
        "use crate::features::pages::*;
",
    );
    for import in extra_page_imports(manifest, resolved, listing) {
        out.push_str(&format!(
            "{import}
"
        ));
    }
    out.push_str(
        "use crate::shell::page::Page;

",
    );
    out.push_str(
        "pub fn create_page(page: Page, window: &mut Window, cx: &mut App) -> Option<AnyView> {
",
    );
    if pages.is_empty() {
        out.push_str(
            "    let _ = (page, window, cx);
    None
",
        );
    } else {
        out.push_str(
            "    match page {
",
        );
        for (_, page) in &pages {
            out.push_str(&format!(
                "        Page::{} => Some(cx.new(|cx| {}).into()),
",
                page.variant, page.ctor
            ));
        }
        out.push_str(
            "    }
",
        );
    }
    out.push_str(
        "}
",
    );
    out
}

fn render_command_table(manifest: &Manifest, resolved: &BTreeSet<String>) -> GenResult<String> {
    let pages = selected_pages(manifest, resolved);
    let mut rows: Vec<(String, String, Option<String>)> = Vec::new();
    let mut seen: BTreeMap<String, String> = BTreeMap::new();
    for (_, page) in &pages {
        let id = format!("nav.{}", page.host);
        if seen.insert(id.clone(), page.variant.clone()).is_some() {
            return Err(GenError::resolution(format!("duplicate command {id}")));
        }
        rows.push((id, page.title.clone(), Some(page.variant.clone())));
    }
    for module in manifest.sorted_modules() {
        if !resolved.contains(&module.id) {
            continue;
        }
        for command in &module.commands {
            if seen.insert(command.id.clone(), module.id.clone()).is_some() {
                return Err(GenError::resolution(format!(
                    "duplicate command {} in module {}",
                    command.id, module.id
                )));
            }
            if let Some(variant) = &command.page
                && !pages.iter().any(|(_, p)| &p.variant == variant)
            {
                return Err(GenError::resolution(format!(
                    "module {} command {} references unselected page {variant}",
                    module.id, command.id
                )));
            }
            rows.push((
                command.id.clone(),
                command.title.clone(),
                command.page.clone(),
            ));
        }
    }
    let mut out = String::new();
    out.push_str("pub struct CommandSpec {\n    pub id: &'static str,\n    pub title: &'static str,\n    pub page: Option<crate::shell::page::Page>,\n}\n\n");
    out.push_str("pub const COMMANDS: &[CommandSpec] = &[\n");
    for (id, title, page) in &rows {
        let page_expr = match page {
            Some(variant) => format!("Some(crate::shell::page::Page::{variant})"),
            None => "None".to_string(),
        };
        out.push_str(&format!(
            "    CommandSpec {{ id: {}, title: {}, page: {page_expr} }},\n",
            rust_str(id),
            rust_str(title)
        ));
    }
    out.push_str("];\n\n");
    out.push_str("pub fn command(id: &str) -> Option<&'static CommandSpec> {\n    COMMANDS.iter().find(|spec| spec.id == id)\n}\n");
    Ok(out)
}

fn render_module_init(manifest: &Manifest, resolved: &BTreeSet<String>) -> String {
    let mut out = String::new();
    let ids: Vec<String> = manifest
        .sorted_modules()
        .iter()
        .filter(|m| resolved.contains(&m.id))
        .map(|m| m.id.clone())
        .collect();
    out.push_str("pub const MODULES: &[&str] = &[");
    for id in &ids {
        out.push_str(&rust_str(id));
        out.push_str(", ");
    }
    out.push_str("];\n\n");
    out.push_str("pub fn is_enabled(module: &str) -> bool {\n    MODULES.contains(&module)\n}\n\n");
    out.push_str("pub fn init_modules() {\n");
    for module in manifest.sorted_modules() {
        if !resolved.contains(&module.id) {
            continue;
        }
        if let Some(init) = &module.init {
            let expr = init.trim().trim_end_matches(';');
            out.push_str(&format!("    {expr}();\n"));
        }
    }
    out.push_str("}\n");
    out
}

fn render_pages_mod(
    manifest: &Manifest,
    resolved: &BTreeSet<String>,
    listing: &[String],
) -> String {
    let pages = selected_pages(manifest, resolved);
    let mut mods: BTreeSet<String> = BTreeSet::new();
    let mut exports: BTreeSet<(String, String)> = BTreeSet::new();
    for (module, page) in &pages {
        if let Some(module_path) = page_module_path(module, listing) {
            mods.insert(module_path.clone());
            exports.insert((module_path, ctor_type_name(&page.ctor)));
        }
    }
    let mut out = String::new();
    for module_path in &mods {
        out.push_str(&format!(
            "pub mod {};
",
            module_path
        ));
    }
    if !mods.is_empty() && !exports.is_empty() {
        out.push('\n');
    }
    for (module_path, type_name) in &exports {
        out.push_str(&format!(
            "pub use {}::{};
",
            module_path, type_name
        ));
    }
    out
}

fn migration_sql(source: &dyn Source, migration: &MigrationDef) -> GenResult<String> {
    if let Some(file) = &migration.file {
        if let Some(bytes) = source.read_file(file)? {
            return Ok(String::from_utf8_lossy(&bytes).into_owned());
        }
        if migration.sql.is_empty() {
            return Err(GenError::resolution(format!(
                "migration {} file not found in source: {file}",
                migration.version
            )));
        }
    }
    Ok(migration.sql.clone())
}

fn render_migrations_rs(
    manifest: &Manifest,
    source: &dyn Source,
    resolved: &BTreeSet<String>,
    tombstones: &BTreeSet<String>,
) -> GenResult<String> {
    let mut live: Vec<(String, String, String)> = Vec::new();
    for module in manifest.sorted_modules() {
        if !resolved.contains(&module.id) {
            continue;
        }
        for migration in &module.migrations {
            live.push((
                migration.version.clone(),
                migration.name.clone(),
                migration_sql(source, migration)?,
            ));
        }
    }
    let mut dead: Vec<(String, String, String)> = Vec::new();
    for module in manifest.modules.values() {
        if resolved.contains(&module.id) {
            continue;
        }
        for migration in &module.migrations {
            if tombstones.contains(&migration.version) {
                if live.iter().any(|entry| entry.0 == migration.version) {
                    return Err(GenError::resolution(format!(
                        "migration version {} is both live and tombstoned",
                        migration.version
                    )));
                }
                let sql =
                    migration_sql(source, migration).unwrap_or_else(|_| migration.sql.clone());
                dead.push((migration.version.clone(), migration.name.clone(), sql));
            }
        }
    }
    let mut entries: Vec<(String, String, String, bool)> = Vec::new();
    for (version, name, sql) in live {
        entries.push((version, name, sql, false));
    }
    for (version, name, sql) in dead {
        entries.push((version, name, sql, true));
    }
    entries.sort_by(|a, b| {
        crate::manifest::migration_sort_key(&a.0).cmp(&crate::manifest::migration_sort_key(&b.0))
    });
    let mut out = String::new();
    out.push_str("pub struct Migration {\n    pub version: &'static str,\n    pub name: &'static str,\n    pub sql: &'static str,\n    pub tombstone: bool,\n}\n\n");
    out.push_str("pub const MIGRATIONS: &[Migration] = &[\n");
    for (version, name, sql, tombstone) in &entries {
        out.push_str(&format!(
            "    Migration {{ version: {}, name: {}, sql: {}, tombstone: {} }},\n",
            rust_str(version),
            rust_str(name),
            rust_str(sql),
            tombstone
        ));
    }
    out.push_str("];\n");
    Ok(out)
}

fn collect_locale_leaves(value: &serde_yaml::Value, prefix: &str, out: &mut BTreeSet<String>) {
    match value {
        serde_yaml::Value::Mapping(map) => {
            for (key, child) in map.iter() {
                let segment = key
                    .as_str()
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| format!("{key:?}"));
                let path = if prefix.is_empty() {
                    segment
                } else {
                    format!("{prefix}.{segment}")
                };
                collect_locale_leaves(child, &path, out);
            }
        }
        serde_yaml::Value::Sequence(items) => {
            for item in items {
                collect_locale_leaves(item, prefix, out);
            }
        }
        _ => {
            if !prefix.is_empty() {
                out.insert(prefix.to_string());
            }
        }
    }
}

fn locale_pattern_matches(pattern: &str, leaf: &str) -> bool {
    if pattern.contains('.') {
        return leaf == pattern || leaf.starts_with(&format!("{pattern}."));
    }
    let first = leaf.split('.').next().unwrap_or(leaf);
    if pattern.ends_with('_') && !pattern.contains('*') {
        return first.starts_with(pattern);
    }
    wildcard_match(pattern, first)
}

fn filter_yaml(
    value: &serde_yaml::Value,
    path: &str,
    owned: &BTreeSet<String>,
) -> Option<serde_yaml::Value> {
    match value {
        serde_yaml::Value::Mapping(map) => {
            let mut out = serde_yaml::Mapping::new();
            for (key, child) in map.iter() {
                let segment = key
                    .as_str()
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| format!("{key:?}"));
                let child_path = if path.is_empty() {
                    segment
                } else {
                    format!("{path}.{segment}")
                };
                if let Some(filtered) = filter_yaml(child, &child_path, owned) {
                    out.insert(key.clone(), filtered);
                }
            }
            if out.is_empty() {
                None
            } else {
                Some(serde_yaml::Value::Mapping(out))
            }
        }
        _ => {
            let owned_here = owned.contains(path)
                || owned
                    .iter()
                    .any(|leaf| leaf.starts_with(&format!("{path}.")));
            if path.is_empty() || owned_here {
                Some(value.clone())
            } else {
                None
            }
        }
    }
}

fn sort_yaml(value: &serde_yaml::Value) -> serde_yaml::Value {
    match value {
        serde_yaml::Value::Mapping(map) => {
            let mut entries: Vec<(String, serde_yaml::Value, serde_yaml::Value)> = Vec::new();
            for (key, child) in map.iter() {
                appended_sort_entry(&mut entries, key.clone(), child.clone());
            }
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            let mut out = serde_yaml::Mapping::new();
            for (_, key, child) in entries {
                out.insert(key, sort_yaml(&child));
            }
            serde_yaml::Value::Mapping(out)
        }
        serde_yaml::Value::Sequence(items) => {
            serde_yaml::Value::Sequence(items.iter().map(sort_yaml).collect())
        }
        other => other.clone(),
    }
}

fn appended_sort_entry(
    entries: &mut Vec<(String, serde_yaml::Value, serde_yaml::Value)>,
    key: serde_yaml::Value,
    child: serde_yaml::Value,
) {
    let label = key
        .as_str()
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("{key:?}"));
    entries.push((label, key, child));
}

fn render_locale(
    manifest: &Manifest,
    resolved: &BTreeSet<String>,
    value: &serde_yaml::Value,
    locale_name: &str,
) -> GenResult<String> {
    let mut leaves: BTreeSet<String> = BTreeSet::new();
    collect_locale_leaves(value, "", &mut leaves);
    let mut owners: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for leaf in &leaves {
        for module in manifest.sorted_modules() {
            if !resolved.contains(&module.id) {
                continue;
            }
            if module
                .locales
                .iter()
                .any(|pattern| locale_pattern_matches(pattern, leaf))
            {
                owners
                    .entry(leaf.clone())
                    .or_default()
                    .insert(module.id.clone());
            }
        }
        let claimed_by_any_module = manifest.modules.values().any(|module| {
            module
                .locales
                .iter()
                .any(|pattern| locale_pattern_matches(pattern, leaf))
        });
        if !claimed_by_any_module {
            owners
                .entry(leaf.clone())
                .or_default()
                .insert("core".to_string());
        }
    }
    for (leaf, mods) in &owners {
        if mods.len() > 1 {
            return Err(GenError::resolution(format!(
                "locale key {leaf} in {locale_name} claimed by multiple modules: {}",
                mods.iter().cloned().collect::<Vec<_>>().join(", ")
            )));
        }
    }
    let owned: BTreeSet<String> = owners.keys().cloned().collect();
    let filtered = filter_yaml(value, "", &owned)
        .unwrap_or(serde_yaml::Value::Mapping(serde_yaml::Mapping::new()));
    let sorted = sort_yaml(&filtered);
    let text = serde_yaml::to_string(&sorted)?;
    Ok(text)
}

fn render_readme(manifest: &Manifest, meta: &ProjectMeta, resolved: &BTreeSet<String>) -> String {
    let mut out = String::new();
    out.push_str(&format!("# {}\n\n", meta.name));
    out.push_str(&format!("Generated by gpui-starter from preset {}. Edit files freely; the generator tracks the files it wrote in .gpui-starter.json and refuses to overwrite modified ones unless --force is passed.\n\n", meta.preset));
    out.push_str("## Modules\n\n");
    for module in manifest.sorted_modules() {
        if resolved.contains(&module.id) {
            out.push_str(&format!(
                "- {} ({}){}\n",
                module.id,
                module.tier.as_str(),
                if module.experimental {
                    " experimental"
                } else {
                    ""
                }
            ));
        }
    }
    out.push('\n');
    for module in manifest.sorted_modules() {
        if !resolved.contains(&module.id) {
            continue;
        }
        if let Some(server) = &module.server {
            let host = server
                .host
                .clone()
                .unwrap_or_else(|| "127.0.0.1".to_string());
            let port = server.port.unwrap_or(3001);
            out.push_str("## Collab server\n\n");
            out.push_str(&format!("Run `just collab-server` to start {} on {}:{}. It binds loopback only and has no authentication. Do not expose it to a network.\n\n", server.crate_name, host, port));
            break;
        }
    }
    out.push_str("## Identity\n\n");
    out.push_str(&format!("- App name: {}\n", meta.name));
    out.push_str(&format!("- Bundle ID: `{}`\n", meta.app_id));
    out.push_str(&format!("- Link scheme: `{}://`\n", meta.crate_name));
    out.push_str(&format!("- Icons: `{ICON_DIR}/`\n\n"));
    out.push_str("Change the bundle ID or the icon with `gpui-starter regen --app-id org.example.app --icon logo.svg`. The icon must be a square SVG, or a square PNG of at least 512 pixels.\n\n");
    out.push_str("On macOS, `just macos-app --open` builds a signed development bundle and opens it. Notifications and links need the bundle; `cargo run` has no bundle ID.\n\n");
    out.push_str("On Linux, `just linux-install` builds a release and installs the binary, icons and desktop entry under `~/.local`. On Windows, `build.rs` puts the icon in the `.exe`.\n\n");
    out.push_str("## Next steps\n\n");
    out.push_str("```sh\ncargo run\n```\n");
    out
}

fn render_justfile(manifest: &Manifest, resolved: &BTreeSet<String>) -> String {
    let mut out = String::new();
    out.push_str("default:\n    cargo run\n\n");
    out.push_str("build:\n    cargo build\n\n");
    out.push_str("check:\n    cargo check\n\n");
    out.push_str(&format!(
        "macos-app *args:\n    bash {MACOS_SCRIPT} {{{{args}}}}\n\nlinux-install:\n    bash {LINUX_SCRIPT}\n"
    ));
    for module in manifest.sorted_modules() {
        if !resolved.contains(&module.id) {
            continue;
        }
        if let Some(server) = &module.server {
            let recipe = server
                .recipe
                .clone()
                .unwrap_or_else(|| format!("cargo run -p {}", server.crate_name));
            out.push_str(&format!(
                "\ncollab-server:\n    {}\n",
                recipe.replace('\n', " ")
            ));
            break;
        }
    }
    out
}

fn with_identity(
    files: BTreeMap<String, RenderedFile>,
    identity: &Identity,
) -> BTreeMap<String, RenderedFile> {
    files
        .into_values()
        .map(|mut file| {
            if file.path.starts_with(&format!("{ICON_DIR}/")) {
                file.path = identity.rewrite(&file.path);
            } else if (file.path.starts_with("src/") || file.path == "build.rs")
                && let Ok(text) = std::str::from_utf8(&file.bytes)
            {
                file.bytes = identity.rewrite(text).into_bytes();
            }
            (file.path.clone(), file)
        })
        .collect()
}

fn render_linux_script(meta: &ProjectMeta) -> String {
    include_str!("linux-install.sh")
        .replace("@APP_NAME@", &meta.name)
        .replace("@APP_ID@", &meta.app_id)
        .replace("@CRATE_NAME@", &meta.crate_name)
}

fn render_macos_script(meta: &ProjectMeta, resolved: &BTreeSet<String>) -> String {
    let mut usage = String::new();
    for (module, key, reason) in [
        (
            "microphone",
            "NSMicrophoneUsageDescription",
            "shows the live input level and waveform.",
        ),
        (
            "system-controls",
            "NSBluetoothAlwaysUsageDescription",
            "shows Bluetooth power and paired devices.",
        ),
    ] {
        if resolved.contains(module) {
            usage.push_str(&format!(
                "  <key>{key}</key>\n  <string>$APP_NAME {reason}</string>\n"
            ));
        }
    }
    include_str!("macos-app.sh")
        .replace("@APP_NAME@", &meta.name)
        .replace("@APP_ID@", &meta.app_id)
        .replace("@CRATE_NAME@", &meta.crate_name)
        .replace("@USAGE_DESCRIPTIONS@\n", &usage)
}

pub fn render_all(
    manifest: &Manifest,
    manifest_bytes: &[u8],
    source: &dyn Source,
    meta: &ProjectMeta,
    resolved: &BTreeSet<String>,
    tombstones: &BTreeSet<String>,
) -> GenResult<(Vec<RenderedFile>, Vec<String>)> {
    let mut warnings: Vec<String> = Vec::new();
    let listing = source.list_files()?;
    let fallback_render = fallback_render_set(source, &listing);
    if fallback_render.is_empty() {
        warnings.push("source wiring is cfg-driven; copying page and AppRoot as-is".to_string());
    }
    let mut all_claimed: BTreeSet<String> = BTreeSet::new();
    for module in manifest.modules.values() {
        let mut patterns = module_copy_patterns(module);
        for dir in server_dirs(module, &listing) {
            patterns.push(format!("{dir}/**"));
        }
        for path in matched_for_patterns(&patterns, &module.exclude, &listing) {
            all_claimed.insert(path);
        }
    }
    let mut matched_by_module: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut claimed_by: BTreeMap<String, String> = BTreeMap::new();
    for module in manifest.sorted_modules() {
        if !resolved.contains(&module.id) {
            continue;
        }
        for pattern in &module.files {
            if !listing.iter().any(|path| glob_match(pattern, path)) {
                return Err(GenError::resolution(format!(
                    "module {}: file pattern matched nothing in source: {pattern}",
                    module.id
                )));
            }
        }
        for pattern in &module.assets {
            if !listing.iter().any(|path| glob_match(pattern, path)) {
                warnings.push(format!(
                    "module {}: asset pattern matched nothing: {pattern}",
                    module.id
                ));
            }
        }
        for pattern in &module.tests {
            if !listing.iter().any(|path| glob_match(pattern, path)) {
                warnings.push(format!(
                    "module {}: test pattern matched nothing: {pattern}",
                    module.id
                ));
            }
        }
        let mut patterns = module_copy_patterns(module);
        for dir in server_dirs(module, &listing) {
            patterns.push(format!("{dir}/**"));
        }
        let matched = matched_for_patterns(&patterns, &module.exclude, &listing);
        for path in &matched {
            if is_always_generated(path) || fallback_render.contains(path) {
                continue;
            }
            if let Some(other) = claimed_by.insert(path.clone(), module.id.clone())
                && other != module.id
            {
                return Err(GenError::resolution(format!(
                    "file {path} claimed by both {other} and {}",
                    module.id
                )));
            }
        }
        matched_by_module.insert(module.id.clone(), matched);
    }
    let mut files: BTreeMap<String, RenderedFile> = BTreeMap::new();
    let mut vendored_dirs: BTreeSet<String> = BTreeSet::new();
    for (module_id, paths) in &matched_by_module {
        for path in paths {
            if is_always_generated(path) || fallback_render.contains(path) {
                continue;
            }
            if let Some(bytes) = source.read_file(path)? {
                let owner = if vendored_dir_of(path).is_some()
                    || server_dirs(&manifest.modules[module_id], &listing)
                        .iter()
                        .any(|dir| path.starts_with(&format!("{dir}/")))
                {
                    format!("vendored:{module_id}")
                } else if module_id == "core" {
                    "core".to_string()
                } else {
                    module_id.clone()
                };
                if let Some(dir) = vendored_dir_of(path) {
                    vendored_dirs.insert(dir);
                }
                files.insert(
                    path.clone(),
                    RenderedFile {
                        path: path.clone(),
                        owner,
                        bytes,
                    },
                );
            } else {
                return Err(GenError::resolution(format!(
                    "source file listed but unreadable: {path}"
                )));
            }
        }
    }
    for module in manifest.sorted_modules() {
        if !resolved.contains(&module.id) {
            continue;
        }
        for dir in server_dirs(module, &listing) {
            vendored_dirs.insert(dir);
        }
    }
    for path in &listing {
        if is_always_generated(path) || fallback_render.contains(path) || all_claimed.contains(path)
        {
            continue;
        }
        if (path.starts_with("src/")
            || path.starts_with("assets/")
            || path.starts_with("themes/")
            || path == "build.rs")
            && let Some(bytes) = source.read_file(path)?
        {
            files.insert(
                path.clone(),
                RenderedFile {
                    path: path.clone(),
                    owner: "core".to_string(),
                    bytes,
                },
            );
        }
    }
    let identity = Identity::new(&meta.name, &meta.crate_name, &meta.app_id);
    let mut files = with_identity(files, &identity);
    if let Some(icon) = &meta.icon {
        files.retain(|path, _| !path.starts_with(&format!("{ICON_DIR}/")));
        for file in icon.files(&meta.crate_name)? {
            files.insert(file.path.clone(), file);
        }
    }
    let insert_generated =
        |files: &mut BTreeMap<String, RenderedFile>, path: &str, bytes: Vec<u8>| {
            files.insert(
                path.to_string(),
                RenderedFile {
                    path: path.to_string(),
                    owner: "generated".to_string(),
                    bytes,
                },
            );
        };
    let mut generated: Vec<(String, Vec<u8>)> = Vec::new();
    generated.push((
        "Cargo.toml".to_string(),
        render_cargo(
            manifest,
            source,
            meta,
            resolved,
            &vendored_dirs,
            &files,
            &mut warnings,
        )?
        .into_bytes(),
    ));
    if resolved.contains("gallery") {
        generated.push((
            CARGO_CONFIG_PATH.to_string(),
            CARGO_CONFIG.as_bytes().to_vec(),
        ));
    }
    if fallback_render.contains("src/shell/page.rs") {
        generated.push((
            "src/shell/page.rs".to_string(),
            render_page_rs(manifest, resolved).into_bytes(),
        ));
    }
    if fallback_render.contains("src/shell/registry.rs") {
        generated.push((
            "src/shell/registry.rs".to_string(),
            render_registry_rs(manifest, resolved, &listing).into_bytes(),
        ));
    }
    if fallback_render.contains("src/services/command_table.rs") {
        generated.push((
            "src/services/command_table.rs".to_string(),
            render_command_table(manifest, resolved)?.into_bytes(),
        ));
    }
    if fallback_render.contains("src/app/module_init.rs") {
        generated.push((
            "src/app/module_init.rs".to_string(),
            render_module_init(manifest, resolved).into_bytes(),
        ));
    }
    if fallback_render.contains("src/features/pages/mod.rs") {
        generated.push((
            "src/features/pages/mod.rs".to_string(),
            render_pages_mod(manifest, resolved, &listing).into_bytes(),
        ));
    }
    if fallback_render.contains("src/state/migrations.rs") {
        generated.push((
            "src/state/migrations.rs".to_string(),
            render_migrations_rs(manifest, source, resolved, tombstones)?.into_bytes(),
        ));
    }
    generated.push((
        "justfile".to_string(),
        render_justfile(manifest, resolved).into_bytes(),
    ));
    generated.push((
        LINUX_SCRIPT.to_string(),
        render_linux_script(meta).into_bytes(),
    ));
    generated.push((
        MACOS_SCRIPT.to_string(),
        render_macos_script(meta, resolved).into_bytes(),
    ));
    generated.push((
        "README.md".to_string(),
        render_readme(manifest, meta, resolved).into_bytes(),
    ));
    generated.push((
        ".gitignore".to_string(),
        b"/target\n.gpui-starter.journal.json\n.gpui-starter.lock\n*.gpui-starter-tmp\n*.gpui-starter-staging/\n".to_vec(),
    ));
    generated.push(("modules.toml".to_string(), manifest_bytes.to_vec()));
    if let Some(bytes) = source.read_file("Cargo.lock")? {
        generated.push(("Cargo.lock".to_string(), bytes));
    }
    let en_bytes = source
        .read_file("locales/en.yml")?
        .ok_or_else(|| GenError::resolution("source locales/en.yml missing"))?;
    let en_value: serde_yaml::Value = serde_yaml::from_slice(&en_bytes)?;
    let en_text = identity.rewrite(&render_locale(manifest, resolved, &en_value, "en")?);
    generated.push(("locales/en.yml".to_string(), en_text.into_bytes()));
    for path in &listing {
        if !path.starts_with("locales/") || path == "locales/en.yml" {
            continue;
        }
        if !(path.ends_with(".yml") || path.ends_with(".yaml")) {
            continue;
        }
        let stem = path
            .trim_start_matches("locales/")
            .trim_end_matches(".yml")
            .trim_end_matches(".yaml");
        let wanted = format!("locale-{}", stem.to_ascii_lowercase());
        let wanted_short = wanted
            .strip_suffix("-cn")
            .map(|p| p.to_string())
            .unwrap_or_else(|| wanted.clone());
        let has_locale_pack = manifest.modules.keys().any(|id| id.starts_with("locale-"));
        let declared = manifest.sorted_modules().iter().any(|module| {
            resolved.contains(&module.id) && module.locale_files.iter().any(|file| file == path)
        });
        if (resolved.contains(&wanted)
            || resolved.contains(&wanted_short)
            || (!has_locale_pack && declared))
            && let Some(bytes) = source.read_file(path)?
        {
            let value: serde_yaml::Value = serde_yaml::from_slice(&bytes)?;
            let text = identity.rewrite(&render_locale(manifest, resolved, &value, stem)?);
            generated.push((path.clone(), text.into_bytes()));
        }
    }
    for (path, bytes) in generated {
        insert_generated(&mut files, &path, bytes);
    }
    if let Some(lock) = files.get_mut("Cargo.lock") {
        lock.owner = "user".to_string();
    }
    if let Some(bytes) = source.read_file("LICENSE")? {
        insert_generated(&mut files, "LICENSE", bytes);
    } else if !files.contains_key("LICENSE") {
        let text = format!("MIT License\n\nGenerated project {}\n", meta.name);
        insert_generated(&mut files, "LICENSE", text.into_bytes());
    }
    Ok((files.into_values().collect(), warnings))
}
