use std::path::{Component, Path, PathBuf};

use crate::error::{GenError, GenResult};

const WINDOWS_RESERVED: &[&str] = &[
    "con", "prn", "aux", "nul", "clock$", "conin$", "conout$", "com1", "com2", "com3", "com4",
    "com5", "com6", "com7", "com8", "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7",
    "lpt8", "lpt9",
];

pub fn is_reserved_component(segment: &str) -> bool {
    let base = segment.split('.').next().unwrap_or(segment);
    WINDOWS_RESERVED.contains(&base.to_ascii_lowercase().as_str())
}

fn validate_segment(segment: &str, allow_wildcard: bool) -> GenResult<()> {
    if segment.is_empty() {
        return Err(GenError::usage("empty path segment"));
    }
    if segment.ends_with('.') || segment.ends_with(' ') {
        return Err(GenError::usage(format!(
            "path segment ends with dot or space: {segment}"
        )));
    }
    for ch in segment.chars() {
        if ch.is_control() || matches!(ch, '<' | '>' | '"' | '|') {
            return Err(GenError::usage(format!(
                "invalid character in path segment: {segment}"
            )));
        }
        if ch == ':' {
            return Err(GenError::usage(format!(
                "invalid character in path segment: {segment}"
            )));
        }
        if matches!(ch, '*' | '?') && !allow_wildcard {
            return Err(GenError::usage(format!(
                "wildcard in concrete path: {segment}"
            )));
        }
    }
    if !segment.contains('*') && !segment.contains('?') && is_reserved_component(segment) {
        return Err(GenError::usage(format!("reserved windows name: {segment}")));
    }
    Ok(())
}

pub fn validate_relative_path(input: &str) -> GenResult<PathBuf> {
    if input.is_empty() {
        return Err(GenError::usage("empty path"));
    }
    if input.contains('\\') {
        return Err(GenError::usage(format!("backslash in path: {input}")));
    }
    let path = Path::new(input);
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => {
                let segment = part.to_string_lossy();
                validate_segment(&segment, false)?;
                out.push(part);
            }
            Component::CurDir => {}
            other => {
                return Err(GenError::usage(format!(
                    "unsafe path component in {input}: {other:?}"
                )));
            }
        }
    }
    if out.as_os_str().is_empty() {
        return Err(GenError::usage("empty path"));
    }
    Ok(out)
}

pub fn validate_pattern(input: &str) -> GenResult<String> {
    if input.is_empty() {
        return Err(GenError::usage("empty path pattern"));
    }
    if input.contains('\\') {
        return Err(GenError::usage(format!(
            "backslash in path pattern: {input}"
        )));
    }
    if input.starts_with('/') {
        return Err(GenError::usage(format!("absolute path pattern: {input}")));
    }
    let mut segments: Vec<String> = Vec::new();
    for segment in input.split('/') {
        if segment.is_empty() || segment == "." {
            continue;
        }
        if segment == ".." {
            return Err(GenError::usage(format!(
                "parent traversal in path pattern: {input}"
            )));
        }
        validate_segment(segment, true)?;
        segments.push(segment.to_string());
    }
    if segments.is_empty() {
        return Err(GenError::usage("empty path pattern"));
    }
    Ok(segments.join("/"))
}

pub fn validate_no_symlink_ancestors(root: &Path, rel: &str) -> GenResult<()> {
    let rel_path = validate_relative_path(rel)?;
    let components: Vec<_> = rel_path.components().collect();
    let mut current = root.to_path_buf();
    for (index, component) in components.iter().enumerate() {
        if index + 1 == components.len() {
            break;
        }
        current.push(component.as_os_str());
        match std::fs::symlink_metadata(&current) {
            Ok(meta) if meta.file_type().is_symlink() => {
                return Err(GenError::io(format!(
                    "symlink in path component: {}",
                    current.display()
                )));
            }
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => break,
            Err(e) => {
                return Err(GenError::io(format!("stat {}: {e}", current.display())));
            }
        }
    }
    Ok(())
}

pub fn to_posix(path: &Path) -> String {
    let mut parts: Vec<String> = Vec::new();
    for component in path.components() {
        if let Component::Normal(part) = component {
            parts.push(part.to_string_lossy().into_owned());
        }
    }
    parts.join("/")
}

pub fn slugify(name: &str) -> GenResult<String> {
    if name.is_empty() || name.trim() != name {
        return Err(GenError::usage(
            "project name must be non-empty without surrounding space",
        ));
    }
    if name.contains('/') || name.contains('\\') || name.chars().any(|c| c.is_control()) {
        return Err(GenError::usage(format!("invalid project name: {name}")));
    }
    let mut slug = String::new();
    let mut pending_sep = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            if pending_sep && !slug.is_empty() {
                slug.push('-');
            }
            pending_sep = false;
            slug.push(ch.to_ascii_lowercase());
        } else {
            pending_sep = true;
        }
    }
    if slug.is_empty() {
        return Err(GenError::usage(format!(
            "project name has no letters or digits: {name}"
        )));
    }
    if is_reserved_component(&slug) {
        slug.push_str("-app");
    }
    Ok(slug)
}

pub struct ProjectNames {
    pub slug: String,
    pub crate_name: String,
    pub app_id: String,
}

pub fn validate_app_name(name: &str) -> GenResult<()> {
    if name
        .chars()
        .all(|ch| ch.is_alphanumeric() || " -_.'".contains(ch))
    {
        return Ok(());
    }
    Err(GenError::usage(format!(
        "app name may hold letters, digits, spaces and - _ . ' only: {name}"
    )))
}

pub fn validate_app_id(app_id: &str) -> GenResult<()> {
    let is_label = |label: &str| {
        label.starts_with(|ch: char| ch.is_ascii_alphabetic())
            && !label.ends_with('-')
            && label
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
    };
    let labels: Vec<&str> = app_id.split('.').collect();
    if labels.len() >= 2 && labels.iter().all(|label| is_label(label)) {
        return Ok(());
    }
    Err(GenError::usage(format!(
        "bundle ID must look like org.example.app, using letters, digits and hyphens: {app_id}"
    )))
}

pub fn derive_names(name: &str) -> GenResult<ProjectNames> {
    let slug = slugify(name)?;
    validate_app_name(name)?;
    let crate_name = if slug.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        format!("app-{slug}")
    } else {
        slug.clone()
    };
    let app_id = format!("com.example.{crate_name}");
    Ok(ProjectNames {
        slug,
        crate_name,
        app_id,
    })
}
