use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::error::{GenError, GenResult};
use crate::manifest::{Manifest, Tier};

#[derive(Debug, Clone)]
pub struct Resolution {
    pub requested: BTreeSet<String>,
    pub resolved: BTreeSet<String>,
}

pub fn current_platform() -> &'static str {
    if cfg!(target_family = "wasm") {
        "wasm"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "android") {
        "android"
    } else if cfg!(target_os = "ios") {
        "ios"
    } else if cfg!(target_os = "linux") {
        "linux"
    } else {
        "unknown"
    }
}

pub fn canonicalize(manifest: &Manifest, ids: &[String]) -> GenResult<BTreeSet<String>> {
    let mut out = BTreeSet::new();
    let mut unknown: Vec<String> = Vec::new();
    for id in ids {
        match manifest.canonical_id(id) {
            Some(canonical) => {
                out.insert(canonical);
            }
            None => unknown.push(id.clone()),
        }
    }
    if !unknown.is_empty() {
        let available: Vec<String> = manifest
            .sorted_modules()
            .iter()
            .map(|m| m.id.clone())
            .collect();
        return Err(GenError::resolution(format!(
            "unknown module(s): {} (available: {})",
            unknown.join(", "),
            available.join(", ")
        )));
    }
    Ok(out)
}

fn expand_requires(manifest: &Manifest, base: &BTreeSet<String>) -> GenResult<BTreeSet<String>> {
    let mut resolved: BTreeSet<String> = BTreeSet::new();
    let mut with_core = base.clone();
    for core in manifest.core_ids() {
        with_core.insert(core);
    }
    for root in &with_core {
        if resolved.contains(root) {
            continue;
        }
        if !manifest.modules.contains_key(root) {
            return Err(GenError::resolution(format!("unknown module {root}")));
        }
        let mut path: Vec<String> = vec![root.clone()];
        let mut in_path: BTreeSet<String> = BTreeSet::from([root.clone()]);
        let mut frames: Vec<(String, usize)> = vec![(root.clone(), 0)];
        while let Some((id, child_index)) = frames.last_mut() {
            let module = &manifest.modules[id];
            if *child_index < module.requires.len() {
                let required = module.requires[*child_index].clone();
                *child_index += 1;
                let canonical = manifest.canonical_id(&required).ok_or_else(|| {
                    GenError::resolution(format!("module {id} requires unknown module {required}"))
                })?;
                if resolved.contains(&canonical) {
                    continue;
                }
                if in_path.contains(&canonical) {
                    return Err(GenError::resolution(format!(
                        "requires cycle: {} -> {canonical}",
                        path.join(" -> ")
                    )));
                }
                path.push(canonical.clone());
                in_path.insert(canonical.clone());
                frames.push((canonical, 0));
            } else {
                resolved.insert(id.clone());
                in_path.remove(id.as_str());
                path.pop();
                frames.pop();
            }
        }
    }
    Ok(resolved)
}

pub fn platform_allows(platforms: &[String], current: &str) -> bool {
    if platforms.is_empty() {
        return true;
    }
    let mut positive: Vec<String> = Vec::new();
    for raw in platforms {
        let entry = raw.trim().to_ascii_lowercase();
        if let Some(negated) = entry.strip_prefix('!') {
            if platform_matches(negated, current) {
                return false;
            }
        } else {
            positive.push(entry);
        }
    }
    if positive.is_empty() {
        return true;
    }
    positive
        .iter()
        .any(|entry| platform_matches(entry, current))
}

fn platform_matches(entry: &str, current: &str) -> bool {
    match entry {
        "any" | "*" | "all" => true,
        "native" | "desktop" | "native-only" => current != "wasm",
        "wasm" | "web" | "wasm-only" => current == "wasm",
        "wasm-stub" => current == "wasm",
        "not-wasm" | "not-web" => current != "wasm",
        other => other == current,
    }
}

fn check_platforms(manifest: &Manifest, resolved: &BTreeSet<String>) -> GenResult<()> {
    let current = current_platform();
    for id in resolved {
        let module = &manifest.modules[id];
        if !platform_allows(&module.platforms, current) {
            return Err(GenError::resolution(format!(
                "module {id} requires platform {:?}, current platform is {current}",
                module.platforms
            )));
        }
    }
    Ok(())
}

fn conflict_pairs(manifest: &Manifest) -> BTreeMap<String, BTreeSet<String>> {
    let mut map: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for module in manifest.modules.values() {
        for conflict in &module.conflicts {
            if let Some(canonical) = manifest.canonical_id(conflict) {
                map.entry(module.id.clone())
                    .or_default()
                    .insert(canonical.clone());
                map.entry(canonical).or_default().insert(module.id.clone());
            }
        }
    }
    map
}

fn check_conflicts(manifest: &Manifest, resolved: &BTreeSet<String>) -> GenResult<()> {
    let pairs = conflict_pairs(manifest);
    for id in resolved {
        if let Some(others) = pairs.get(id) {
            for other in others {
                if other != id && resolved.contains(other) {
                    return Err(GenError::resolution(format!(
                        "modules {id} and {other} conflict"
                    )));
                }
            }
        }
    }
    Ok(())
}

pub fn resolve(manifest: &Manifest, requested: &BTreeSet<String>) -> GenResult<Resolution> {
    let canonical_group: BTreeSet<String> = {
        let mut set = BTreeSet::new();
        for id in requested {
            match manifest.canonical_id(id) {
                Some(c) => {
                    set.insert(c);
                }
                None => return Err(GenError::resolution(format!("unknown module {id}"))),
            }
        }
        set
    };
    let resolved = expand_requires(manifest, &canonical_group)?;
    check_platforms(manifest, &resolved)?;
    check_conflicts(manifest, &resolved)?;
    Ok(Resolution {
        requested: canonical_group,
        resolved,
    })
}

pub fn preset_requested(manifest: &Manifest, preset: &str) -> GenResult<BTreeSet<String>> {
    match preset {
        "minimal" => Ok(manifest.core_ids()),
        "standard" | "default" => Ok(manifest.standard_ids()),
        "full" | "all" => Ok(manifest.all_ids()),
        other => Err(GenError::usage(format!(
            "unknown preset {other} (expected minimal, standard, or full)"
        ))),
    }
}

fn dependents_of(
    manifest: &Manifest,
    within: &BTreeSet<String>,
    targets: &BTreeSet<String>,
) -> BTreeSet<String> {
    let mut reverse: HashMap<String, BTreeSet<String>> = HashMap::new();
    for id in within {
        let Some(module) = manifest.modules.get(id) else {
            continue;
        };
        for required in &module.requires {
            if let Some(canonical) = manifest.canonical_id(required) {
                reverse.entry(canonical).or_default().insert(id.clone());
            }
        }
    }
    let mut found: BTreeSet<String> = BTreeSet::new();
    let mut queue: Vec<String> = targets.iter().cloned().collect();
    while let Some(current) = queue.pop() {
        if let Some(deps) = reverse.get(&current) {
            for dep in deps {
                if !targets.contains(dep) && found.insert(dep.clone()) {
                    queue.push(dep.clone());
                }
            }
        }
    }
    found
}

pub fn resolve_remove(
    manifest: &Manifest,
    current_requested: &BTreeSet<String>,
    current_resolved: &BTreeSet<String>,
    remove_ids: &[String],
    with_dependents: bool,
) -> GenResult<Resolution> {
    for id in current_requested.iter().chain(current_resolved.iter()) {
        if !manifest.modules.contains_key(id) {
            return Err(GenError::resolution(format!("unknown module {id}")));
        }
    }
    let remove_canonical = canonicalize(manifest, remove_ids)?;
    for id in &remove_canonical {
        if manifest.modules[id].tier == Tier::Core {
            return Err(GenError::resolution(format!(
                "module {id} is core and cannot be removed"
            )));
        }
    }
    let initial: BTreeSet<String> = remove_canonical
        .intersection(current_resolved)
        .cloned()
        .collect();
    let dependents = dependents_of(manifest, current_resolved, &initial);
    if !dependents.is_empty() && !with_dependents {
        let pairs: Vec<String> = dependents.iter().cloned().collect();
        return Err(GenError::resolution(format!(
            "cannot remove {} because {} require(s) it; pass --with-dependents to remove them too",
            initial.iter().cloned().collect::<Vec<_>>().join(", "),
            pairs.join(", ")
        )));
    }
    let remove_set: BTreeSet<String> = initial.union(&dependents).cloned().collect();
    let requested_after: BTreeSet<String> =
        current_requested.difference(&remove_set).cloned().collect();
    let resolution = resolve(manifest, &requested_after)?;
    let stray: Vec<String> = resolution
        .resolved
        .intersection(&remove_set)
        .cloned()
        .collect();
    if !stray.is_empty() {
        return Err(GenError::resolution(format!(
            "removing {} would still require {}",
            remove_set.iter().cloned().collect::<Vec<_>>().join(", "),
            stray.join(", ")
        )));
    }
    Ok(resolution)
}

pub fn resolve_add(
    manifest: &Manifest,
    current_requested: &BTreeSet<String>,
    add_ids: &[String],
) -> GenResult<Resolution> {
    let add_canonical = canonicalize(manifest, add_ids)?;
    let mut requested = current_requested.clone();
    requested.extend(add_canonical);
    resolve(manifest, &requested)
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deep_requires_chain_resolves_iteratively() {
        let depth = 20_000;
        let mut text = String::new();
        for index in 0..depth {
            text.push_str(&format!("[module.m{index}]\ntier = \"standard\"\n"));
            if index + 1 < depth {
                text.push_str(&format!("requires = [\"m{}\"]\n", index + 1));
            }
        }
        let manifest = crate::manifest::parse_manifest(text.as_bytes()).unwrap();
        let requested = BTreeSet::from(["m0".to_string()]);
        let resolution = resolve(&manifest, &requested).unwrap();
        assert_eq!(resolution.resolved.len(), depth);
        assert!(resolution.resolved.contains("m19999"));
    }

    #[test]
    fn requires_cycle_still_errors() {
        let text = "[module.a]\ntier = \"standard\"\nrequires = [\"b\"]\n[module.b]\ntier = \"standard\"\nrequires = [\"a\"]\n";
        let manifest = crate::manifest::parse_manifest(text.as_bytes()).unwrap();
        let requested = BTreeSet::from(["a".to_string()]);
        let error = resolve(&manifest, &requested).unwrap_err();
        assert!(error.message.contains("requires cycle"), "{error:?}");
    }
}
