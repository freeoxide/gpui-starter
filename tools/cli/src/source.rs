use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use include_dir::{Dir, DirEntry, File, include_dir};

use crate::error::{GenError, GenResult};
use crate::paths::validate_relative_path;

static EMBEDDED_MANIFEST: &str = include_str!(concat!(env!("OUT_DIR"), "/template/modules.toml"));
static EMBEDDED_CARGO: &str = include_str!(concat!(env!("OUT_DIR"), "/template/Cargo.toml"));
static EMBEDDED_LOCK: &str = include_str!(concat!(env!("OUT_DIR"), "/template/Cargo.lock"));
static EMBEDDED_LICENSE: &str = include_str!(concat!(env!("OUT_DIR"), "/template/LICENSE"));
static EMBEDDED_BUILD_RS: &str = include_str!(concat!(env!("OUT_DIR"), "/template/build.rs"));
static ROOT_SRC: Dir<'static> = include_dir!("$OUT_DIR/template/src");
static ROOT_ASSETS: Dir<'static> = include_dir!("$OUT_DIR/template/assets");
static ROOT_LOCALES: Dir<'static> = include_dir!("$OUT_DIR/template/locales");
static ROOT_THEMES: Dir<'static> = include_dir!("$OUT_DIR/template/themes");
static ROOT_AUTH: Dir<'static> = include_dir!("$OUT_DIR/template/crates/gpui-auth");
static ROOT_COLLAB_PROTOCOL: Dir<'static> = include_dir!("$OUT_DIR/template/demo/collab-protocol");
static ROOT_COLLAB_SERVER: Dir<'static> = include_dir!("$OUT_DIR/template/demo/collab-server");

#[derive(Debug, Clone)]
pub struct FoundDep {
    pub name: String,
    pub spec: toml::Value,
    pub target: Option<String>,
}

pub trait Source: Send + Sync {
    fn manifest_bytes(&self) -> GenResult<Vec<u8>>;
    fn read_file(&self, rel: &str) -> GenResult<Option<Vec<u8>>>;
    fn list_files(&self) -> GenResult<Vec<String>>;
    fn dep_specs(&self) -> GenResult<BTreeMap<String, Vec<FoundDep>>> {
        let mut out: BTreeMap<String, Vec<FoundDep>> = BTreeMap::new();
        let Some(bytes) = self.read_file("Cargo.toml")? else {
            return Ok(out);
        };
        let Ok(text) = std::str::from_utf8(&bytes) else {
            return Ok(out);
        };
        let Ok(value) = toml::from_str::<toml::Value>(text) else {
            return Ok(out);
        };
        collect_deps(&value, &mut out);
        Ok(out)
    }
}

fn collect_from_table(
    table: &toml::value::Table,
    target: Option<String>,
    out: &mut BTreeMap<String, Vec<FoundDep>>,
) {
    for (name, spec) in table.iter() {
        out.entry(name.clone()).or_default().push(FoundDep {
            name: name.clone(),
            spec: spec.clone(),
            target: target.clone(),
        });
    }
}

fn collect_deps(value: &toml::Value, out: &mut BTreeMap<String, Vec<FoundDep>>) {
    let Some(root) = value.as_table() else { return };
    if let Some(ws) = root
        .get("workspace")
        .and_then(|v| v.get("dependencies"))
        .and_then(|v| v.as_table())
    {
        collect_from_table(ws, None, out);
    }
    if let Some(deps) = root.get("dependencies").and_then(|v| v.as_table()) {
        collect_from_table(deps, None, out);
    }
    if let Some(deps) = root.get("dev-dependencies").and_then(|v| v.as_table()) {
        collect_from_table(deps, None, out);
    }
    if let Some(targets) = root.get("target").and_then(|v| v.as_table()) {
        for (cfg_name, cfg_value) in targets.iter() {
            if let Some(deps) = cfg_value.get("dependencies").and_then(|v| v.as_table()) {
                collect_from_table(deps, Some(cfg_name.clone()), out);
            }
        }
    }
}

const SKIPPED_DIRS: &[&str] = &["target", ".git", "node_modules"];
const WEBSITE_DIR: &str = "web";

pub struct FsSource {
    pub root: PathBuf,
}

impl FsSource {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }
    fn check_symlink_ancestors(&self, rel: &Path) -> GenResult<()> {
        let mut current = self.root.clone();
        for component in rel.components() {
            current.push(component.as_os_str());
            if let Ok(meta) = std::fs::symlink_metadata(&current) {
                if meta.file_type().is_symlink() {
                    return Err(GenError::resolution(format!(
                        "symlink in source path: {}",
                        current.display()
                    )));
                }
            } else {
                return Ok(());
            }
        }
        Ok(())
    }
}

impl Source for FsSource {
    fn manifest_bytes(&self) -> GenResult<Vec<u8>> {
        let path = self.root.join("modules.toml");
        std::fs::read(&path)
            .map_err(|e| GenError::resolution(format!("read {}: {e}", path.display())))
    }
    fn read_file(&self, rel: &str) -> GenResult<Option<Vec<u8>>> {
        let rel_path = validate_relative_path(rel)?;
        self.check_symlink_ancestors(&rel_path)?;
        let full = self.root.join(&rel_path);
        match std::fs::read(&full) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(GenError::io(format!("read {}: {e}", full.display()))),
        }
    }
    fn list_files(&self) -> GenResult<Vec<String>> {
        if !self.root.is_dir() {
            return Err(GenError::resolution(format!(
                "source directory not found: {}",
                self.root.display()
            )));
        }
        let mut out: Vec<String> = Vec::new();
        let mut stack: Vec<PathBuf> = vec![self.root.clone()];
        while let Some(dir) = stack.pop() {
            let entries = std::fs::read_dir(&dir)
                .map_err(|e| GenError::io(format!("read {}: {e}", dir.display())))?;
            for entry in entries {
                let entry = entry?;
                let name = entry.file_name().to_string_lossy().into_owned();
                let is_website = name == WEBSITE_DIR && dir == self.root;
                if is_website || SKIPPED_DIRS.contains(&name.as_str()) {
                    continue;
                }
                let path = entry.path();
                let meta = match std::fs::symlink_metadata(&path) {
                    Ok(meta) => meta,
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                    Err(e) => return Err(GenError::io(format!("read {}: {e}", path.display()))),
                };
                let rel = path.strip_prefix(&self.root).unwrap_or(&path).to_path_buf();
                let rel_posix = crate::paths::to_posix(&rel);
                if rel_posix == crate::state::STATE_FILE || rel_posix == crate::state::JOURNAL_FILE
                {
                    continue;
                }
                if meta.file_type().is_symlink() {
                    out.push(rel_posix);
                } else if meta.is_dir() {
                    stack.push(path);
                } else if meta.is_file() {
                    out.push(rel_posix);
                }
            }
        }
        out.sort();
        Ok(out)
    }
}

pub struct EmbeddedSource;

fn embedded_file(mut dir: &'static Dir<'static>, rel: &str) -> Option<&'static File<'static>> {
    let mut segments = rel.split('/');
    let name = segments.next_back()?;
    for segment in segments {
        dir = dir
            .dirs()
            .find(|sub| sub.path().file_name() == Some(segment.as_ref()))?;
    }
    dir.files()
        .find(|file| file.path().file_name() == Some(name.as_ref()))
}

fn embedded_walk(dir: &Dir<'static>, prefix: &str, out: &mut Vec<String>) {
    for entry in dir.entries() {
        match entry {
            DirEntry::File(file) => {
                let name = file
                    .path()
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let full = if prefix.is_empty() {
                    name
                } else {
                    format!("{prefix}/{name}")
                };
                out.push(full);
            }
            DirEntry::Dir(sub) => {
                let name = sub
                    .path()
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let full = if prefix.is_empty() {
                    name
                } else {
                    format!("{prefix}/{name}")
                };
                embedded_walk(sub, &full, out);
            }
        }
    }
}

static EMBEDDED_TREES: [(&Dir<'static>, &str); 7] = [
    (&ROOT_SRC, "src"),
    (&ROOT_ASSETS, "assets"),
    (&ROOT_LOCALES, "locales"),
    (&ROOT_THEMES, "themes"),
    (&ROOT_AUTH, "crates/gpui-auth"),
    (&ROOT_COLLAB_PROTOCOL, "demo/collab-protocol"),
    (&ROOT_COLLAB_SERVER, "demo/collab-server"),
];

impl Source for EmbeddedSource {
    fn manifest_bytes(&self) -> GenResult<Vec<u8>> {
        Ok(EMBEDDED_MANIFEST.as_bytes().to_vec())
    }
    fn read_file(&self, rel: &str) -> GenResult<Option<Vec<u8>>> {
        let rel_path = validate_relative_path(rel)?;
        let posix = crate::paths::to_posix(&rel_path);
        if posix == "modules.toml" {
            return Ok(Some(EMBEDDED_MANIFEST.as_bytes().to_vec()));
        }
        if posix == "Cargo.toml" {
            return Ok(Some(EMBEDDED_CARGO.as_bytes().to_vec()));
        }
        if posix == "Cargo.lock" {
            return Ok(Some(EMBEDDED_LOCK.as_bytes().to_vec()));
        }
        if posix == "LICENSE" {
            return Ok(Some(EMBEDDED_LICENSE.as_bytes().to_vec()));
        }
        if posix == "build.rs" {
            return Ok(Some(EMBEDDED_BUILD_RS.as_bytes().to_vec()));
        }
        for (dir, prefix) in EMBEDDED_TREES {
            if let Some(rest) = posix
                .strip_prefix(prefix)
                .and_then(|rest| rest.strip_prefix('/'))
            {
                return Ok(embedded_file(dir, rest).map(|file| file.contents().to_vec()));
            }
        }
        Ok(None)
    }
    fn list_files(&self) -> GenResult<Vec<String>> {
        let mut out = Vec::new();
        for (dir, prefix) in EMBEDDED_TREES {
            embedded_walk(dir, prefix, &mut out);
        }
        out.push("Cargo.toml".to_string());
        out.push("Cargo.lock".to_string());
        out.push("LICENSE".to_string());
        out.push("build.rs".to_string());
        out.push("modules.toml".to_string());
        out.sort();
        Ok(out)
    }
}

pub fn open_explicit_source(path: &Path) -> GenResult<std::sync::Arc<dyn Source>> {
    let root = if path.is_file() {
        if path.file_name().and_then(|n| n.to_str()) == Some("modules.toml") {
            path.parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| PathBuf::from("."))
        } else {
            return Err(GenError::usage(format!(
                "--source file must be modules.toml: {}",
                path.display()
            )));
        }
    } else {
        path.to_path_buf()
    };
    let manifest = root.join("modules.toml");
    if !manifest.is_file() {
        return Err(GenError::resolution(format!(
            "source {} has no modules.toml",
            root.display()
        )));
    }
    Ok(std::sync::Arc::new(FsSource::new(root)))
}

pub fn discover_source(start: &Path) -> Option<PathBuf> {
    let mut current = if start.is_absolute() {
        start.to_path_buf()
    } else {
        std::env::current_dir().ok()?.join(start)
    };
    loop {
        if current.join("modules.toml").is_file()
            && current.join("src").is_dir()
            && !current.join(crate::state::STATE_FILE).exists()
        {
            return Some(current);
        }
        if !current.pop() {
            return None;
        }
    }
}

pub fn resolve_source(explicit: Option<&Path>) -> GenResult<std::sync::Arc<dyn Source>> {
    if let Some(path) = explicit {
        return open_explicit_source(path);
    }
    if let Ok(cwd) = std::env::current_dir()
        && let Some(found) = discover_source(&cwd)
    {
        let manifest_path = found.join("modules.toml");
        if std::fs::read(&manifest_path).is_ok() {
            return Ok(std::sync::Arc::new(FsSource::new(found)));
        }
    }
    Ok(std::sync::Arc::new(EmbeddedSource))
}

pub fn glob_match(pattern: &str, path: &str) -> bool {
    wildcard_match(
        pattern.split('/'),
        path.split('/'),
        |part| part == "**",
        |part, segment| part != "**" && segment_match(part, segment),
    )
}

pub(crate) fn segment_match(pattern: &str, value: &str) -> bool {
    wildcard_match(
        pattern.chars(),
        value.chars(),
        |part| part == '*',
        |part, ch| part == '?' || part == ch,
    )
}

fn wildcard_match<P, V>(
    mut pattern: P,
    mut value: V,
    is_star: impl Fn(P::Item) -> bool + Copy,
    matches: impl Fn(P::Item, V::Item) -> bool,
) -> bool
where
    P: Iterator + Clone,
    V: Iterator + Clone,
    P::Item: Copy,
{
    let mut star: Option<(P, V)> = None;
    loop {
        let mut value_rest = value.clone();
        let Some(item) = value_rest.next() else {
            return pattern.all(is_star);
        };
        let mut pattern_rest = pattern.clone();
        match pattern_rest.next() {
            Some(part) if matches(part, item) => {
                pattern = pattern_rest;
                value = value_rest;
            }
            Some(part) if is_star(part) => {
                pattern = pattern_rest;
                star = Some((pattern.clone(), value.clone()));
            }
            _ => {
                let Some((after_star, resume)) = &mut star else {
                    return false;
                };
                resume.next();
                pattern = after_star.clone();
                value = resume.clone();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference_glob(pattern: &str, path: &str) -> bool {
        let pattern: Vec<&str> = pattern.split('/').collect();
        let path: Vec<&str> = path.split('/').collect();
        let (n, m) = (pattern.len(), path.len());
        let mut dp = vec![vec![false; m + 1]; n + 1];
        dp[n][m] = true;
        for i in (0..n).rev() {
            for j in (0..=m).rev() {
                dp[i][j] = if pattern[i] == "**" {
                    dp[i + 1][j] || (j < m && dp[i][j + 1])
                } else {
                    j < m && reference_segment(pattern[i], path[j]) && dp[i + 1][j + 1]
                };
            }
        }
        dp[0][0]
    }

    fn reference_segment(pattern: &str, value: &str) -> bool {
        let pattern: Vec<char> = pattern.chars().collect();
        let value: Vec<char> = value.chars().collect();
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

    fn joined(parts: &[&str], separator: &str, max: u32) -> Vec<String> {
        let mut out = vec![String::new()];
        let mut last = vec![String::new()];
        for length in 1..=max {
            last = last
                .iter()
                .flat_map(|head| {
                    parts.iter().map(move |part| {
                        if length == 1 {
                            part.to_string()
                        } else {
                            format!("{head}{separator}{part}")
                        }
                    })
                })
                .collect();
            out.extend(last.iter().cloned());
        }
        out
    }

    #[test]
    fn embedded_file_agrees_with_get_file() {
        let listing = EmbeddedSource.list_files().expect("embedded listing");
        for (dir, prefix) in EMBEDDED_TREES {
            for path in &listing {
                let Some(rest) = path
                    .strip_prefix(prefix)
                    .and_then(|rest| rest.strip_prefix('/'))
                else {
                    continue;
                };
                let parent = rest.rsplit_once('/').map_or("", |(parent, _)| parent);
                for wanted in [rest, parent, &format!("{rest}/x"), &format!("x/{rest}")] {
                    assert_eq!(
                        embedded_file(dir, wanted).map(File::path),
                        dir.get_file(wanted).map(File::path),
                        "{prefix}: {wanted:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn segment_match_agrees_with_the_reference() {
        let patterns = joined(&["a", "b", "é", "界", "*", "?"], "", 4);
        let values = joined(&["a", "b", "é", "界", "*", "?"], "", 3);
        for pattern in &patterns {
            for value in &values {
                assert_eq!(
                    segment_match(pattern, value),
                    reference_segment(pattern, value),
                    "{pattern:?} against {value:?}"
                );
            }
        }
    }

    #[test]
    fn glob_match_agrees_with_the_reference() {
        let patterns = joined(&["", "a", "é界", "**", "*?", "?*", "a*"], "/", 4);
        let paths = joined(&["", "a", "ab", "é界", "**"], "/", 3);
        for pattern in &patterns {
            for path in &paths {
                assert_eq!(
                    glob_match(pattern, path),
                    reference_glob(pattern, path),
                    "{pattern:?} against {path:?}"
                );
            }
        }
    }
}
