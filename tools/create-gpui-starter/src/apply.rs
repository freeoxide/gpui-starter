use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{GenError, GenResult};
use crate::plan::Plan;
use crate::state::{JOURNAL_FILE, state_path};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct JournalEntry {
    path: String,
    existed: bool,
    backup: Option<String>,
    link_target: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Journal {
    phase: String,
    entries: Vec<JournalEntry>,
    state_existed: bool,
    state_link_target: Option<String>,
}

pub fn journal_path(project_dir: &Path) -> PathBuf {
    project_dir.join(JOURNAL_FILE)
}

pub fn staging_path(project_dir: &Path) -> PathBuf {
    let mut name = project_dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "project".to_string());
    name.push_str(".create-gpui-starter-staging");
    let parent = project_dir.parent().unwrap_or_else(|| Path::new("."));
    parent.join(name)
}

fn remove_dir_all_if_exists(path: &Path) -> GenResult<()> {
    if path.exists() || path.symlink_metadata().is_ok() {
        std::fs::remove_dir_all(path)
            .map_err(|e| GenError::io(format!("remove {}: {e}", path.display())))?;
    }
    Ok(())
}

fn write_bytes_atomic(path: &Path, bytes: &[u8]) -> GenResult<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)
            .map_err(|e| GenError::io(format!("create {}: {e}", parent.display())))?;
    }
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "tmp".to_string());
    let tmp_name = format!("{file_name}.create-gpui-starter-tmp");
    let tmp_path = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.join(&tmp_name),
        _ => PathBuf::from(&tmp_name),
    };
    if tmp_path.symlink_metadata().is_ok() {
        let _ = std::fs::remove_file(&tmp_path);
    }
    {
        let mut file = std::fs::File::create(&tmp_path)
            .map_err(|e| GenError::io(format!("create {}: {e}", tmp_path.display())))?;
        use std::io::Write;
        file.write_all(bytes)
            .map_err(|e| GenError::io(format!("write {}: {e}", tmp_path.display())))?;
        file.sync_all()
            .map_err(|e| GenError::io(format!("sync {}: {e}", tmp_path.display())))?;
    }
    if let Ok(meta) = path.symlink_metadata()
        && meta.is_dir()
        && !meta.file_type().is_symlink()
    {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(GenError::io(format!(
            "target is a directory: {}",
            path.display()
        )));
    }
    std::fs::rename(&tmp_path, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp_path);
        GenError::io(format!(
            "rename {} -> {}: {e}",
            tmp_path.display(),
            path.display()
        ))
    })?;
    Ok(())
}

fn prune_empty_parents(project_dir: &Path, rel: &str) {
    let mut current = Path::new(rel).parent().map(|p| p.to_path_buf());
    while let Some(parent) = current {
        if parent.as_os_str().is_empty() || parent == Path::new(".") {
            break;
        }
        let full = project_dir.join(&parent);
        if std::fs::remove_dir(&full).is_err() {
            break;
        }
        current = parent.parent().map(|p| p.to_path_buf());
    }
}

fn make_symlink(target: &str, path: &Path) -> GenResult<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| GenError::io(e.to_string()))?;
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, path).map_err(|e| GenError::io(e.to_string()))?;
    }
    #[cfg(windows)]
    {
        let target_path = Path::new(target);
        if target_path.is_dir() {
            std::os::windows::fs::symlink_dir(target_path, path)
                .map_err(|e| GenError::io(e.to_string()))?;
        } else {
            std::os::windows::fs::symlink_file(target_path, path)
                .map_err(|e| GenError::io(e.to_string()))?;
        }
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (target, path);
        return Err(GenError::io("symlink restore unsupported on this platform"));
    }
    Ok(())
}

fn read_journal(project_dir: &Path) -> GenResult<Option<Journal>> {
    let path = journal_path(project_dir);
    match std::fs::read(&path) {
        Ok(bytes) => Ok(Some(serde_json::from_slice(&bytes)?)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(GenError::io(format!("read {}: {e}", path.display()))),
    }
}

fn write_journal(project_dir: &Path, journal: &Journal) -> GenResult<()> {
    let mut bytes = serde_json::to_vec_pretty(journal)?;
    bytes.push(b'\n');
    write_bytes_atomic(&journal_path(project_dir), &bytes)
}

fn rollback(project_dir: &Path, staging: &Path, journal: &Journal) -> GenResult<()> {
    let backup_root = staging.join("backup");
    for entry in journal.entries.iter().rev() {
        let full = project_dir.join(&entry.path);
        if entry.existed {
            if let Some(target) = &entry.link_target {
                if full.symlink_metadata().is_ok() {
                    let _ = std::fs::remove_file(&full);
                }
                make_symlink(target, &full)?;
            } else if let Some(backup_name) = &entry.backup {
                let backup_path = backup_root.join(backup_name);
                let bytes = std::fs::read(&backup_path).map_err(|e| {
                    GenError::io(format!("read backup {}: {e}", backup_path.display()))
                })?;
                write_bytes_atomic(&full, &bytes)?;
            }
        } else if full.symlink_metadata().is_ok() {
            let _ = std::fs::remove_file(&full);
            prune_empty_parents(project_dir, &entry.path);
        }
    }
    let state_full = state_path(project_dir);
    if journal.state_existed {
        if let Some(target) = &journal.state_link_target {
            if state_full.symlink_metadata().is_ok() {
                let _ = std::fs::remove_file(&state_full);
            }
            make_symlink(target, &state_full)?;
        } else {
            let backup_path = backup_root.join("state");
            if let Ok(bytes) = std::fs::read(&backup_path) {
                write_bytes_atomic(&state_full, &bytes)?;
            }
        }
    } else if state_full.symlink_metadata().is_ok() {
        let _ = std::fs::remove_file(&state_full);
    }
    let _ = std::fs::remove_file(journal_path(project_dir));
    let _ = remove_dir_all_if_exists(staging);
    Ok(())
}

pub fn recover(project_dir: &Path) -> GenResult<bool> {
    let staging = staging_path(project_dir);
    let Some(journal) = read_journal(project_dir)? else {
        if staging.symlink_metadata().is_ok() {
            remove_dir_all_if_exists(&staging)?;
        }
        return Ok(false);
    };
    if journal.phase == "committed" {
        let _ = std::fs::remove_file(journal_path(project_dir));
        let _ = remove_dir_all_if_exists(&staging);
        return Ok(true);
    }
    rollback(project_dir, &staging, &journal)?;
    Ok(true)
}

pub fn has_pending_journal(project_dir: &Path) -> bool {
    journal_path(project_dir).symlink_metadata().is_ok()
}

fn ensure_project_not_root(project_dir: &Path) -> GenResult<()> {
    if project_dir.as_os_str().is_empty() || project_dir.parent().is_none() {
        return Err(GenError::usage("invalid project directory"));
    }
    Ok(())
}

pub fn apply_plan(plan: &Plan) -> GenResult<()> {
    let project_dir = &plan.project_dir;
    ensure_project_not_root(project_dir)?;
    if has_pending_journal(project_dir) {
        recover(project_dir)?;
    }
    let staging = staging_path(project_dir);
    if staging.symlink_metadata().is_ok() {
        remove_dir_all_if_exists(&staging)?;
    }
    let rendered_root = staging.join("rendered");
    let backup_root = staging.join("backup");
    std::fs::create_dir_all(&rendered_root)
        .map_err(|e| GenError::io(format!("create {}: {e}", rendered_root.display())))?;
    std::fs::create_dir_all(&backup_root)
        .map_err(|e| GenError::io(format!("create {}: {e}", backup_root.display())))?;
    let attempt = apply_inner(plan, project_dir, &staging, &rendered_root, &backup_root);
    if let Err(err) = attempt {
        if let Ok(Some(journal)) = read_journal(project_dir) {
            let mut rollback_error: Option<String> = None;
            if let Err(e) = rollback(project_dir, &staging, &journal) {
                rollback_error = Some(e.to_string());
            }
            if let Some(rb) = rollback_error {
                return Err(GenError::io(format!("{err}; rollback failed: {rb}")));
            }
            return Err(err);
        }
        let _ = remove_dir_all_if_exists(&staging);
        return Err(err);
    }
    Ok(())
}

fn apply_inner(
    plan: &Plan,
    project_dir: &Path,
    staging: &Path,
    rendered_root: &Path,
    backup_root: &Path,
) -> GenResult<()> {
    for file in &plan.writes {
        crate::paths::validate_relative_path(&file.path)?;
        let staged = rendered_root.join(&file.path);
        if let Some(parent) = staged.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| GenError::io(format!("create {}: {e}", parent.display())))?;
        }
        std::fs::write(&staged, &file.bytes)
            .map_err(|e| GenError::io(format!("write {}: {e}", staged.display())))?;
    }
    let mut entries: Vec<JournalEntry> = Vec::new();
    let mut affected: Vec<String> = plan.writes.iter().map(|f| f.path.clone()).collect();
    affected.extend(plan.deletes.iter().cloned());
    affected.sort();
    affected.dedup();
    for (index, rel) in affected.iter().enumerate() {
        crate::paths::validate_relative_path(rel)?;
        let full = project_dir.join(rel);
        let meta = std::fs::symlink_metadata(&full);
        match meta {
            Ok(m) if m.file_type().is_symlink() => {
                let target = std::fs::read_link(&full)
                    .map(|t| t.to_string_lossy().into_owned())
                    .unwrap_or_default();
                entries.push(JournalEntry {
                    path: rel.clone(),
                    existed: true,
                    backup: None,
                    link_target: Some(target),
                });
            }
            Ok(m) if m.is_file() => {
                let backup_name = index.to_string();
                let backup_path = backup_root.join(&backup_name);
                std::fs::copy(&full, &backup_path)
                    .map_err(|e| GenError::io(format!("backup {rel}: {e}")))?;
                entries.push(JournalEntry {
                    path: rel.clone(),
                    existed: true,
                    backup: Some(backup_name),
                    link_target: None,
                });
            }
            Ok(_) => {
                return Err(GenError::io(format!("target is not a regular file: {rel}")));
            }
            Err(_) => {
                entries.push(JournalEntry {
                    path: rel.clone(),
                    existed: false,
                    backup: None,
                    link_target: None,
                });
            }
        }
    }
    let state_full = state_path(project_dir);
    let (state_existed, state_link_target) = match std::fs::symlink_metadata(&state_full) {
        Ok(m) if m.file_type().is_symlink() => {
            let target = std::fs::read_link(&state_full)
                .map(|t| t.to_string_lossy().into_owned())
                .unwrap_or_default();
            (true, Some(target))
        }
        Ok(m) if m.is_file() => {
            std::fs::copy(&state_full, backup_root.join("state"))
                .map_err(|e| GenError::io(format!("backup state: {e}")))?;
            (true, None)
        }
        Ok(_) => return Err(GenError::io("state path is not a regular file")),
        Err(_) => (false, None),
    };
    std::fs::create_dir_all(project_dir)
        .map_err(|e| GenError::io(format!("create {}: {e}", project_dir.display())))?;
    let journal = Journal {
        phase: "applying".to_string(),
        entries: entries.clone(),
        state_existed,
        state_link_target: state_link_target.clone(),
    };
    write_journal(project_dir, &journal)?;
    for file in &plan.writes {
        let staged = rendered_root.join(&file.path);
        let bytes = std::fs::read(&staged)
            .map_err(|e| GenError::io(format!("read staged {}: {e}", staged.display())))?;
        write_bytes_atomic(&project_dir.join(&file.path), &bytes)?;
    }
    for rel in &plan.deletes {
        let full = project_dir.join(rel);
        if full.symlink_metadata().is_ok() {
            std::fs::remove_file(&full).map_err(|e| GenError::io(format!("delete {rel}: {e}")))?;
            prune_empty_parents(project_dir, rel);
        }
    }
    let state_bytes = plan.new_state.to_bytes()?;
    write_bytes_atomic(&state_full, &state_bytes)?;
    let committed = Journal {
        phase: "committed".to_string(),
        entries,
        state_existed,
        state_link_target,
    };
    write_journal(project_dir, &committed)?;
    let _ = std::fs::remove_file(journal_path(project_dir));
    remove_dir_all_if_exists(staging)?;
    Ok(())
}
