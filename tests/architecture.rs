use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

const LAYERS: &[&str] = &[
    "foundation",
    "runtime",
    "platform",
    "ui",
    "persistence",
    "state",
    "services",
    "features",
    "gallery",
    "shell",
    "app",
];

const NAVIGATION: &[&str] = &["page", "route"];

type Module = (String, String);

fn src() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("read source dir") {
        let path = entry.expect("read dir entry").path();
        let name = path.to_string_lossy().into_owned();
        if path.is_dir() {
            rust_files(&path, out);
        } else if name.ends_with(".rs")
            && !name.ends_with(".test.rs")
            && !name.ends_with(".tests.rs")
        {
            out.push(path);
        }
    }
}

fn split_top_level(group: &str) -> Vec<String> {
    let mut depth = 0;
    let mut parts = vec![String::new()];
    for c in group.chars() {
        match c {
            '{' => depth += 1,
            '}' if depth == 0 => break,
            '}' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(String::new());
                continue;
            }
            _ => {}
        }
        parts.last_mut().expect("parts starts non-empty").push(c);
    }
    parts
        .into_iter()
        .map(|part| part.trim().to_string())
        .filter(|part| !part.is_empty())
        .collect()
}

fn segments(path: &str) -> Vec<String> {
    path.split("::")
        .map(|part| {
            part.trim()
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect::<String>()
        })
        .take_while(|part| !part.is_empty())
        .collect()
}

fn root_aliases() -> HashMap<String, Module> {
    let lib = fs::read_to_string(src().join("lib.rs")).expect("read lib.rs");
    let mut aliases = HashMap::new();
    for statement in lib.split("pub use ").skip(1) {
        let statement = statement.split(';').next().expect("statement");
        let (prefix, names) = match statement.split_once('{') {
            Some((prefix, group)) => (prefix.trim_end_matches("::"), split_top_level(group)),
            None => statement.rsplit_once("::").map_or_else(
                || panic!("cannot parse re-export: {statement}"),
                |(prefix, name)| (prefix, vec![name.to_string()]),
            ),
        };
        let layer = segments(prefix).remove(0);
        for name in names {
            let (module, alias) = name.split_once(" as ").unwrap_or((&name, &name));
            aliases.insert(
                alias.trim().to_string(),
                (layer.clone(), module.trim().to_string()),
            );
        }
    }
    aliases
}

fn references(source: &str, aliases: &HashMap<String, Module>) -> Vec<Module> {
    let code: String = source
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut found = Vec::new();
    for (at, _) in code.match_indices("crate::") {
        let rest = &code[at + "crate::".len()..];
        let paths = match rest.strip_prefix('{') {
            Some(group) => split_top_level(group),
            None => vec![rest.chars().take(200).collect()],
        };
        for path in paths {
            let path = segments(&path);
            let Some(first) = path.first() else { continue };
            if LAYERS.contains(&first.as_str()) {
                found.push((first.clone(), path.get(1).cloned().unwrap_or_default()));
            } else if let Some(module) = aliases.get(first) {
                found.push(module.clone());
            }
        }
    }
    found
}

#[test]
fn modules_only_import_from_layers_below_them() {
    let rank = |layer: &str| LAYERS.iter().position(|known| *known == layer);
    let aliases = root_aliases();
    let mut violations = Vec::new();
    for (from, layer) in LAYERS.iter().enumerate() {
        let mut files = Vec::new();
        rust_files(&src().join(layer), &mut files);
        assert!(!files.is_empty(), "layer {layer} has no source files");
        for file in files {
            let source = fs::read_to_string(&file).expect("read source file");
            for (target, module) in references(&source, &aliases) {
                let navigation = target == "shell" && NAVIGATION.contains(&module.as_str());
                if !navigation && rank(&target).is_some_and(|to| to > from) {
                    violations.push(format!("{} -> {target}::{module}", file.display()));
                }
            }
        }
    }
    violations.sort();
    violations.dedup();
    assert!(
        violations.is_empty(),
        "these imports point up a layer (order: {LAYERS:?}, see src/CONTEXT.md):\n{}",
        violations.join("\n")
    );
}

#[test]
fn an_import_from_a_higher_layer_is_found_through_aliases_and_groups() {
    let aliases = root_aliases();
    let found = references(
        "use crate::{errors::AppError, root::AppRoot};\ncrate::app::window::open();",
        &aliases,
    );
    for expected in [
        ("foundation", "errors"),
        ("shell", "root"),
        ("app", "window"),
    ] {
        let expected = (expected.0.to_string(), expected.1.to_string());
        assert!(
            found.contains(&expected),
            "{expected:?} missing in {found:?}"
        );
    }
}
