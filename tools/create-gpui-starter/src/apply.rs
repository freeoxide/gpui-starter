use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{GenError, GenResult};
use crate::plan::Plan;
use crate::state::{JOURNAL_FILE, ProjectState, STATE_FILE, state_path};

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

const TMP_SUFFIX: &str = ".create-gpui-starter-tmp";
const STAGING_MARKER: &str = ".create-gpui-starter-staging";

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
    let tmp_name = format!("{file_name}{TMP_SUFFIX}");
    let tmp_path = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.join(&tmp_name),
        _ => PathBuf::from(&tmp_name),
    };
    remove_if_present(&tmp_path)?;
    let write_result = (|| -> std::io::Result<()> {
        use std::io::Write;
        let mut file = std::fs::File::create(&tmp_path)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        Ok(())
    })();
    if let Err(e) = write_result {
        let _ = remove_if_present(&tmp_path);
        return Err(GenError::io(format!("write {}: {e}", tmp_path.display())));
    }
    if let Ok(meta) = path.symlink_metadata()
        && meta.is_dir()
        && !meta.file_type().is_symlink()
    {
        let _ = remove_if_present(&tmp_path);
        return Err(GenError::io(format!(
            "target is a directory: {}",
            path.display()
        )));
    }
    std::fs::rename(&tmp_path, path).map_err(|e| {
        let _ = remove_if_present(&tmp_path);
        GenError::io(format!(
            "rename {} -> {}: {e}",
            tmp_path.display(),
            path.display()
        ))
    })?;
    Ok(())
}

fn is_owned_staging(path: &Path) -> bool {
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return false;
    };
    if !meta.is_dir() || meta.file_type().is_symlink() {
        return false;
    }
    if let Ok(marker) = std::fs::symlink_metadata(path.join(STAGING_MARKER)) {
        return marker.is_file() && !marker.file_type().is_symlink();
    }
    std::fs::read_dir(path)
        .map(|mut entries| entries.next().is_none())
        .unwrap_or(false)
}

fn sweep_tmp_files(project_dir: &Path) -> GenResult<()> {
    let mut stack = vec![project_dir.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(_) => continue,
        };
        for entry in entries {
            let Ok(entry) = entry else {
                continue;
            };
            let path = entry.path();
            let meta = match std::fs::symlink_metadata(&path) {
                Ok(meta) => meta,
                Err(_) => continue,
            };
            if meta.file_type().is_symlink() {
                if entry.file_name().to_string_lossy().ends_with(TMP_SUFFIX) {
                    let _ = std::fs::remove_file(&path);
                }
                continue;
            }
            if meta.is_dir() {
                let name = entry.file_name();
                let name = name.to_string_lossy();
                if name.ends_with(TMP_SUFFIX) && std::fs::remove_dir(&path).is_ok() {
                    continue;
                }
                if name != "target" && name != ".git" && name != "node_modules" {
                    stack.push(path);
                }
                continue;
            }
            if meta.is_file() {
                let name = entry.file_name();
                if name.to_string_lossy().ends_with(TMP_SUFFIX) {
                    let _ = std::fs::remove_file(&path);
                }
            }
        }
    }
    Ok(())
}

fn prune_empty_parents(project_dir: &Path, rel: &str) -> GenResult<()> {
    let mut current = Path::new(rel).parent().map(|p| p.to_path_buf());
    while let Some(parent) = current {
        if parent.as_os_str().is_empty() || parent == Path::new(".") {
            break;
        }
        let full = project_dir.join(&parent);
        match std::fs::remove_dir(&full) {
            Ok(()) => {}
            Err(e)
                if e.kind() == std::io::ErrorKind::NotFound
                    || e.kind() == std::io::ErrorKind::DirectoryNotEmpty =>
            {
                break;
            }
            Err(e) => {
                return Err(GenError::io(format!("remove dir {}: {e}", full.display())));
            }
        }
        current = parent.parent().map(|p| p.to_path_buf());
    }
    Ok(())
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
        let resolved = if target_path.is_absolute() {
            target_path.to_path_buf()
        } else {
            path.parent()
                .unwrap_or_else(|| Path::new("."))
                .join(target_path)
        };
        if resolved.is_dir() {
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
    let journal: Option<Journal> = match std::fs::read(&path) {
        Ok(bytes) => Some(serde_json::from_slice(&bytes)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(GenError::io(format!("read {}: {e}", path.display()))),
    };
    if let Some(journal) = &journal {
        if journal.phase != "applying" && journal.phase != "committed" {
            return Err(GenError::io(format!(
                "invalid journal phase: {}",
                journal.phase
            )));
        }
        if journal.state_existed && journal.state_link_target.as_deref() == Some("") {
            return Err(GenError::io("empty state link target in journal"));
        }
        if !journal.state_existed && journal.state_link_target.is_some() {
            return Err(GenError::io(
                "state link target present but state did not exist in journal",
            ));
        }
        for entry in &journal.entries {
            let normalized =
                crate::paths::to_posix(&crate::paths::validate_relative_path(&entry.path)?);
            if normalized == STATE_FILE || normalized == JOURNAL_FILE || normalized == LOCK_FILE {
                return Err(GenError::io(format!(
                    "reserved path in journal: {}",
                    entry.path
                )));
            }
            if let Some(backup) = &entry.backup
                && (backup.is_empty() || !backup.bytes().all(|b| b.is_ascii_digit()))
            {
                return Err(GenError::io(format!(
                    "invalid backup name in journal: {backup}"
                )));
            }
            let exactly_one = entry.backup.is_some() ^ entry.link_target.is_some();
            if entry.existed && !exactly_one {
                return Err(GenError::io(format!(
                    "journal entry {} must have exactly one of backup/link_target",
                    entry.path
                )));
            }
            if !entry.existed && (entry.backup.is_some() || entry.link_target.is_some()) {
                return Err(GenError::io(format!(
                    "journal entry {} for a new file must not carry backup/link_target",
                    entry.path
                )));
            }
            if entry.link_target.as_deref() == Some("") {
                return Err(GenError::io(format!(
                    "empty link target in journal entry {}",
                    entry.path
                )));
            }
        }
    }
    Ok(journal)
}

fn write_journal_direct(path: &Path, bytes: &[u8]) -> GenResult<()> {
    use std::io::Write;
    for _ in 0..3 {
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
        {
            Ok(mut file) => {
                file.write_all(bytes)
                    .map_err(|e| GenError::io(format!("write {}: {e}", path.display())))?;
                file.flush()
                    .map_err(|e| GenError::io(format!("write {}: {e}", path.display())))?;
                return Ok(());
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                match std::fs::symlink_metadata(path) {
                    Ok(meta) if meta.is_dir() && !meta.file_type().is_symlink() => {
                        return Err(GenError::io(format!(
                            "journal path is not a regular file: {}",
                            path.display()
                        )));
                    }
                    Ok(_) => {
                        std::fs::remove_file(path)
                            .map_err(|e| GenError::io(format!("remove {}: {e}", path.display())))?;
                    }
                    Err(stat_err) => {
                        return Err(GenError::io(format!("stat {}: {stat_err}", path.display())));
                    }
                }
            }
            Err(e) => return Err(GenError::io(format!("write {}: {e}", path.display()))),
        }
    }
    Err(GenError::io(format!(
        "could not create journal file: {}",
        path.display()
    )))
}

fn write_journal(project_dir: &Path, journal: &Journal) -> GenResult<()> {
    let mut bytes = serde_json::to_vec_pretty(journal)?;
    bytes.push(b'\n');
    match write_bytes_atomic(&journal_path(project_dir), &bytes) {
        Ok(()) => Ok(()),
        Err(_) => write_journal_direct(&journal_path(project_dir), &bytes),
    }
}

fn rewrite_journal_amended(project_dir: &Path, journal: &Journal) -> GenResult<()> {
    write_journal(project_dir, journal)
}

fn remove_if_present(path: &Path) -> GenResult<()> {
    match std::fs::symlink_metadata(path) {
        Ok(_) => std::fs::remove_file(path)
            .map_err(|e| GenError::io(format!("remove {}: {e}", path.display()))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(GenError::io(format!("stat {}: {e}", path.display()))),
    }
}

fn read_backup_file(path: &Path) -> GenResult<Vec<u8>> {
    let meta = std::fs::symlink_metadata(path)
        .map_err(|e| GenError::io(format!("read backup {}: {e}", path.display())))?;
    if !meta.is_file() || meta.file_type().is_symlink() {
        return Err(GenError::io(format!(
            "backup is not a regular file: {}",
            path.display()
        )));
    }
    std::fs::read(path).map_err(|e| GenError::io(format!("read backup {}: {e}", path.display())))
}

fn rollback(project_dir: &Path, staging: &Path, journal: &Journal) -> GenResult<()> {
    let backup_root = staging.join("backup");
    if let Ok(meta) = std::fs::symlink_metadata(&backup_root)
        && (meta.file_type().is_symlink() || !meta.is_dir())
    {
        return Err(GenError::io(format!(
            "backup directory is not a regular directory: {}",
            backup_root.display()
        )));
    }
    for entry in journal.entries.iter().rev() {
        crate::paths::validate_no_symlink_ancestors(project_dir, &entry.path)?;
        let full = project_dir.join(&entry.path);
        if std::fs::symlink_metadata(&full)
            .map(|meta| meta.is_dir() && !meta.file_type().is_symlink())
            .unwrap_or(false)
        {
            continue;
        }
        if entry.existed {
            if let Some(target) = &entry.link_target {
                remove_if_present(&full)?;
                make_symlink(target, &full)?;
            } else if let Some(backup_name) = &entry.backup {
                let backup_path = backup_root.join(backup_name);
                let bytes = read_backup_file(&backup_path)?;
                write_bytes_atomic(&full, &bytes)?;
            } else {
                return Err(GenError::io(format!(
                    "journal entry {} has no backup",
                    entry.path
                )));
            }
        } else {
            remove_if_present(&full)?;
            prune_empty_parents(project_dir, &entry.path)?;
        }
    }
    let state_full = state_path(project_dir);
    let state_is_dir = std::fs::symlink_metadata(&state_full)
        .map(|meta| meta.is_dir() && !meta.file_type().is_symlink())
        .unwrap_or(false);
    if journal.state_existed && !state_is_dir {
        if let Some(target) = &journal.state_link_target {
            remove_if_present(&state_full)?;
            make_symlink(target, &state_full)?;
        } else {
            let backup_path = backup_root.join("state");
            let bytes = read_backup_file(&backup_path)?;
            write_bytes_atomic(&state_full, &bytes)?;
        }
    } else if !state_is_dir {
        remove_if_present(&state_full)?;
    }
    std::fs::remove_file(journal_path(project_dir))
        .map_err(|e| GenError::io(format!("remove journal: {e}")))?;
    if staging.symlink_metadata().is_ok() && is_owned_staging(staging) {
        remove_dir_all_if_exists(staging)?;
    }
    Ok(())
}

const LOCK_FILE: &str = ".create-gpui-starter.lock";

struct ProjectLock {
    path: PathBuf,
    identity: Option<(u64, u64)>,
}

type LockSnapshot = (Vec<u8>, Option<std::time::SystemTime>, Option<(u64, u64)>);

fn lock_stale_snapshot(path: &Path) -> Option<LockSnapshot> {
    #[cfg(unix)]
    {
        let bytes = std::fs::read(path).ok()?;
        let path_meta = std::fs::metadata(path).ok();
        let modified = path_meta.as_ref().and_then(|meta| meta.modified().ok());
        let identity = path_meta.as_ref().map(|meta| {
            use std::os::unix::fs::MetadataExt;
            (meta.dev(), meta.ino())
        });
        let garbage_is_stale = modified
            .map(|when| {
                when.elapsed()
                    .map(|age: std::time::Duration| age.as_secs() >= 2)
                    .unwrap_or(false)
            })
            .unwrap_or(false);
        let stale = match std::str::from_utf8(&bytes)
            .ok()
            .and_then(|text| text.trim().parse::<i32>().ok())
        {
            Some(pid) if pid > 0 => {
                // SAFETY: kill with signal 0 only probes process existence; pid came from our own lock file.
                let result = unsafe { libc::kill(pid, 0) };
                result == -1 && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
            }
            _ => garbage_is_stale,
        };
        if stale {
            Some((bytes, modified, identity))
        } else {
            None
        }
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        None
    }
}

fn lock_still_stale(path: &Path, snapshot: &LockSnapshot) -> bool {
    let current_meta = std::fs::metadata(path).ok();
    let current_modified = current_meta.as_ref().and_then(|meta| meta.modified().ok());
    #[cfg(unix)]
    let current_identity = current_meta.as_ref().map(|meta| {
        use std::os::unix::fs::MetadataExt;
        (meta.dev(), meta.ino())
    });
    #[cfg(not(unix))]
    let current_identity: Option<(u64, u64)> = None;
    std::fs::read(path)
        .map(|bytes| bytes == snapshot.0)
        .unwrap_or(false)
        && current_modified == snapshot.1
        && current_identity == snapshot.2
}

impl ProjectLock {
    fn acquire(project_dir: &Path) -> GenResult<Self> {
        use std::io::Write;
        std::fs::create_dir_all(project_dir)
            .map_err(|e| GenError::io(format!("create {}: {e}", project_dir.display())))?;
        let path = project_dir.join(LOCK_FILE);
        for _ in 0..2 {
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(mut file) => {
                    #[cfg(unix)]
                    let fd_identity = file.metadata().ok().map(|meta| {
                        use std::os::unix::fs::MetadataExt;
                        (meta.dev(), meta.ino())
                    });
                    #[cfg(not(unix))]
                    let fd_identity: Option<(u64, u64)> = None;
                    if let Err(e) = writeln!(file, "{}", std::process::id()) {
                        drop(file);
                        #[cfg(unix)]
                        {
                            use std::os::unix::fs::MetadataExt;
                            let path_matches = std::fs::metadata(&path)
                                .map(|meta| Some((meta.dev(), meta.ino())) == fd_identity)
                                .unwrap_or(false);
                            if path_matches {
                                let _ = std::fs::remove_file(&path);
                            }
                        }
                        #[cfg(not(unix))]
                        {
                            let _ = fd_identity;
                            let _ = std::fs::remove_file(&path);
                        }
                        return Err(GenError::io(format!("write {}: {e}", path.display())));
                    }
                    #[cfg(unix)]
                    let identity = {
                        use std::os::unix::fs::MetadataExt;
                        let fd_meta = file.metadata().ok();
                        let path_meta = std::fs::metadata(&path).ok();
                        let fd_id = fd_meta.as_ref().map(|meta| (meta.dev(), meta.ino()));
                        let path_id = path_meta.as_ref().map(|meta| (meta.dev(), meta.ino()));
                        let content_ok = std::fs::read_to_string(&path)
                            .map(|text| text.trim() == std::process::id().to_string())
                            .unwrap_or(false);
                        if fd_id.is_none() || fd_id != path_id || !content_ok {
                            if fd_id.is_some() && fd_id == path_id {
                                let _ = std::fs::remove_file(&path);
                            }
                            return Err(GenError::io(format!(
                                "another create-gpui-starter operation is in progress ({})",
                                path.display()
                            )));
                        }
                        fd_id
                    };
                    #[cfg(not(unix))]
                    let identity: Option<(u64, u64)> = None;
                    return Ok(Self { path, identity });
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    if let Some(snapshot) = lock_stale_snapshot(&path)
                        && lock_still_stale(&path, &snapshot)
                    {
                        let _ = std::fs::remove_file(&path);
                        continue;
                    }
                    return Err(GenError::io(format!(
                        "another create-gpui-starter operation is in progress ({}); remove the lock file only if no such process is running",
                        path.display()
                    )));
                }
                Err(e) => {
                    return Err(GenError::io(format!("create {}: {e}", path.display())));
                }
            }
        }
        Err(GenError::io(format!(
            "another create-gpui-starter operation is in progress ({})",
            path.display()
        )))
    }
}

impl Drop for ProjectLock {
    fn drop(&mut self) {
        let own_pid = std::process::id().to_string();
        let content_matches = std::fs::read_to_string(&self.path)
            .map(|text| text.trim() == own_pid.as_str())
            .unwrap_or(false);
        #[cfg(unix)]
        let identity_matches = {
            use std::os::unix::fs::MetadataExt;
            std::fs::metadata(&self.path)
                .map(|meta| Some((meta.dev(), meta.ino())) == self.identity)
                .unwrap_or(false)
        };
        #[cfg(not(unix))]
        let identity_matches = true;
        if content_matches && identity_matches {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

pub fn recover(project_dir: &Path) -> GenResult<bool> {
    ensure_project_not_root(project_dir)?;
    match std::fs::symlink_metadata(project_dir) {
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(e) => {
            return Err(GenError::io(format!("stat {}: {e}", project_dir.display())));
        }
    }
    ensure_project_not_root(project_dir)?;
    let _lock = ProjectLock::acquire(project_dir)?;
    recover_inner(project_dir)
}

fn recover_inner(project_dir: &Path) -> GenResult<bool> {
    let staging = staging_path(project_dir);
    let journal = read_journal(project_dir)?;
    if journal.is_none() && !state_path(project_dir).exists() {
        return Ok(false);
    }
    sweep_tmp_files(project_dir)?;
    let Some(journal) = journal else {
        if staging.symlink_metadata().is_ok() && is_owned_staging(&staging) {
            remove_dir_all_if_exists(&staging)?;
        }
        return Ok(false);
    };
    if journal.phase == "committed" {
        if staging.symlink_metadata().is_ok() && is_owned_staging(&staging) {
            remove_dir_all_if_exists(&staging)?;
        }
        std::fs::remove_file(journal_path(project_dir))
            .map_err(|e| GenError::io(format!("remove journal: {e}")))?;
        return Ok(true);
    }
    rollback(project_dir, &staging, &journal)?;
    Ok(true)
}

pub fn has_pending_journal(project_dir: &Path) -> GenResult<bool> {
    match std::fs::symlink_metadata(journal_path(project_dir)) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(GenError::io(format!(
            "stat {}: {e}",
            journal_path(project_dir).display()
        ))),
    }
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
    let _lock = ProjectLock::acquire(project_dir)?;
    recover_inner(project_dir)?;
    let staging = staging_path(project_dir);
    if staging.symlink_metadata().is_ok() {
        return Err(GenError::io(format!(
            "staging path exists and is not owned by the generator: {}",
            staging.display()
        )));
    }
    std::fs::create_dir_all(&staging)
        .map_err(|e| GenError::io(format!("create {}: {e}", staging.display())))?;
    std::fs::write(staging.join(STAGING_MARKER), b"create-gpui-starter\n")
        .map_err(|e| GenError::io(format!("create staging marker: {e}")))?;
    let rendered_root = staging.join("rendered");
    let backup_root = staging.join("backup");
    std::fs::create_dir_all(&rendered_root)
        .map_err(|e| GenError::io(format!("create {}: {e}", rendered_root.display())))?;
    std::fs::create_dir_all(&backup_root)
        .map_err(|e| GenError::io(format!("create {}: {e}", backup_root.display())))?;
    let attempt = apply_inner(plan, project_dir, &staging, &rendered_root, &backup_root);
    if let Err(err) = attempt {
        match read_journal(project_dir) {
            Ok(Some(journal)) => {
                if let Err(rb) = rollback(project_dir, &staging, &journal) {
                    return Err(GenError::io(format!("{err}; rollback failed: {rb}")));
                }
                return Err(err);
            }
            Ok(None) => {
                if let Err(cleanup) = remove_dir_all_if_exists(&staging) {
                    return Err(GenError::io(format!(
                        "{err}; staging cleanup failed: {cleanup}"
                    )));
                }
                return Err(err);
            }
            Err(journal_err) => {
                return Err(GenError::io(format!(
                    "{err}; journal unreadable, staging kept at {}: {journal_err}",
                    staging.display()
                )));
            }
        }
    }
    Ok(())
}

fn validate_backup_root(backup_root: &Path) -> GenResult<()> {
    let meta = std::fs::symlink_metadata(backup_root)
        .map_err(|e| GenError::io(format!("stat {}: {e}", backup_root.display())))?;
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return Err(GenError::io(format!(
            "backup directory is not a regular directory: {}",
            backup_root.display()
        )));
    }
    Ok(())
}

fn copy_backup_exclusive(src: &Path, dst: &Path) -> GenResult<()> {
    use std::io::Write;
    if let Some(parent) = dst.parent() {
        validate_backup_root(parent)?;
    }
    let mut input = std::fs::File::open(src)
        .map_err(|e| GenError::io(format!("read backup {}: {e}", src.display())))?;
    let mut out = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(dst)
        .map_err(|e| GenError::io(format!("create {}: {e}", dst.display())))?;
    std::io::copy(&mut input, &mut out)
        .map_err(|e| GenError::io(format!("backup {}: {e}", dst.display())))?;
    out.flush()
        .map_err(|e| GenError::io(format!("write {}: {e}", dst.display())))?;
    Ok(())
}

fn normalized_state(state: &ProjectState) -> ProjectState {
    let mut normalized = state.clone();
    for values in [
        &mut normalized.requested_modules,
        &mut normalized.resolved_modules,
        &mut normalized.migration_tombstones,
    ] {
        values.sort();
        values.dedup();
    }
    normalized
}

fn preserve_state_bytes(project_dir: &Path, backup_root: &Path) -> GenResult<()> {
    validate_backup_root(backup_root)?;
    let src = state_path(project_dir);
    let slot = backup_root.join("state");
    match std::fs::symlink_metadata(&src) {
        Ok(meta) if meta.is_file() && !meta.file_type().is_symlink() => {}
        _ => return Ok(()),
    }
    let tmp_slot = backup_root.join("state.preserve-tmp");
    match std::fs::symlink_metadata(&tmp_slot) {
        Ok(meta) if meta.is_dir() && !meta.file_type().is_symlink() => {
            std::fs::remove_dir_all(&tmp_slot)
                .map_err(|e| GenError::io(format!("remove {}: {e}", tmp_slot.display())))?;
        }
        Ok(_) => {
            std::fs::remove_file(&tmp_slot)
                .map_err(|e| GenError::io(format!("remove {}: {e}", tmp_slot.display())))?;
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(GenError::io(format!("stat {}: {e}", tmp_slot.display()))),
    }
    copy_backup_exclusive(&src, &tmp_slot)?;
    match std::fs::symlink_metadata(&slot) {
        Ok(meta) if meta.is_dir() && !meta.file_type().is_symlink() => {
            std::fs::remove_dir_all(&slot)
                .map_err(|e| GenError::io(format!("remove {}: {e}", slot.display())))?;
        }
        Ok(meta) if meta.file_type().is_symlink() => {
            std::fs::remove_file(&slot)
                .map_err(|e| GenError::io(format!("remove {}: {e}", slot.display())))?;
        }
        _ => {}
    }
    std::fs::rename(&tmp_slot, &slot).map_err(|e| {
        GenError::io(format!(
            "rename {} -> {}: {e}",
            tmp_slot.display(),
            slot.display()
        ))
    })
}

fn amend_entry_with_current(
    project_dir: &Path,
    backup_root: &Path,
    entries: &mut [JournalEntry],
    rel: &str,
) -> GenResult<()> {
    let next_name = entries.len().to_string();
    let Some(entry) = entries.iter_mut().find(|entry| entry.path == rel) else {
        return Ok(());
    };
    let full = project_dir.join(rel);
    match std::fs::symlink_metadata(&full) {
        Ok(meta) if meta.file_type().is_symlink() => {
            let target = std::fs::read_link(&full)
                .map(|target| target.to_string_lossy().into_owned())
                .map_err(|e| GenError::io(format!("read link {rel}: {e}")))?;
            entry.existed = true;
            entry.backup = None;
            entry.link_target = Some(target);
        }
        Ok(meta) if meta.is_file() => {
            let name = next_name.clone();
            copy_backup_exclusive(&full, &backup_root.join(&name))?;
            entry.existed = true;
            entry.backup = Some(name);
            entry.link_target = None;
        }
        Ok(_) => {
            return Err(GenError::io(format!(
                "cannot preserve non-file at {rel} during rollback amendment"
            )));
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(GenError::io(format!("stat {}: {e}", full.display()))),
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
    let mut seen_writes: BTreeSet<String> = BTreeSet::new();
    let mut write_files: Vec<&crate::render::RenderedFile> = Vec::new();
    for file in &plan.writes {
        if seen_writes.insert(file.path.clone()) {
            write_files.push(file);
        }
    }
    let mut seen_deletes: BTreeSet<String> = BTreeSet::new();
    let mut delete_paths: Vec<&String> = Vec::new();
    for rel in &plan.deletes {
        if !seen_writes.contains(rel) && seen_deletes.insert(rel.clone()) {
            delete_paths.push(rel);
        }
    }
    let mut affected_check: Vec<String> = write_files.iter().map(|f| f.path.clone()).collect();
    affected_check.extend(delete_paths.iter().map(|s| (*s).clone()));
    affected_check.sort();
    affected_check.dedup();
    for rel in &affected_check {
        crate::paths::validate_no_symlink_ancestors(project_dir, rel)?;
    }
    if !plan.force {
        match &plan.before_state {
            Some(expected_state) => {
                let current_state = ProjectState::load(project_dir).map_err(|e| {
                    if state_path(project_dir).symlink_metadata().is_err() {
                        GenError::blocked(
                            "project state disappeared after planning (pass --force to discard edits)",
                        )
                    } else {
                        GenError::blocked(format!(
                            "project state unreadable after planning (pass --force to discard edits): {}",
                            e.message
                        ))
                    }
                })?;
                if normalized_state(&current_state) != normalized_state(expected_state) {
                    return Err(GenError::blocked(
                        "project state changed since planning (pass --force to discard edits)",
                    ));
                }
            }
            None => {
                if state_path(project_dir).symlink_metadata().is_ok() {
                    return Err(GenError::blocked(
                        "project state appeared after planning (pass --force to discard edits)",
                    ));
                }
            }
        }
    }
    if !plan.force
        && let Some(state) = &plan.before_state
    {
        let problems = state.verify_paths(project_dir, &affected_check);
        if !problems.is_empty() {
            return Err(GenError::blocked(format!(
                "modified generated files block this operation (pass --force to discard edits): {}",
                problems.join("; ")
            )));
        }
    }
    if !plan.force {
        for file in &write_files {
            let tracked = plan
                .before_state
                .as_ref()
                .is_some_and(|state| state.files.contains_key(&file.path));
            if tracked {
                continue;
            }
            let full = project_dir.join(&file.path);
            match std::fs::symlink_metadata(&full) {
                Ok(_) => {
                    return Err(GenError::blocked(format!(
                        "file appeared at {} after planning (pass --force to discard edits)",
                        file.path
                    )));
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(GenError::io(format!("stat {}: {e}", full.display()))),
            }
        }
    }
    for file in &write_files {
        crate::paths::validate_relative_path(&file.path)?;
        let staged = rendered_root.join(&file.path);
        if let Some(parent) = staged.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| GenError::io(format!("create {}: {e}", parent.display())))?;
        }
        {
            use std::io::Write;
            let mut staged_file = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&staged)
                .map_err(|e| GenError::io(format!("write {}: {e}", staged.display())))?;
            staged_file
                .write_all(&file.bytes)
                .map_err(|e| GenError::io(format!("write {}: {e}", staged.display())))?;
        }
    }
    let mut entries: Vec<JournalEntry> = Vec::new();
    let mut affected: Vec<String> = write_files.iter().map(|f| f.path.clone()).collect();
    affected.extend(delete_paths.iter().map(|s| (*s).clone()));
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
                    .map_err(|e| GenError::io(format!("read link {rel}: {e}")))?;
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
                copy_backup_exclusive(&full, &backup_path)?;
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
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                entries.push(JournalEntry {
                    path: rel.clone(),
                    existed: false,
                    backup: None,
                    link_target: None,
                });
            }
            Err(e) => {
                return Err(GenError::io(format!("stat {rel}: {e}")));
            }
        }
    }
    let state_full = state_path(project_dir);
    let (state_existed, state_link_target) = match std::fs::symlink_metadata(&state_full) {
        Ok(m) if m.file_type().is_symlink() => {
            let target = std::fs::read_link(&state_full)
                .map(|t| t.to_string_lossy().into_owned())
                .map_err(|e| GenError::io(format!("read state link: {e}")))?;
            (true, Some(target))
        }
        Ok(m) if m.is_file() => {
            copy_backup_exclusive(&state_full, &backup_root.join("state"))?;
            (true, None)
        }
        Ok(_) => return Err(GenError::io("state path is not a regular file")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (false, None),
        Err(e) => return Err(GenError::io(format!("stat state: {e}"))),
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
    for file in &write_files {
        crate::paths::validate_no_symlink_ancestors(project_dir, &file.path)?;
        if !plan.force {
            let tracked = plan
                .before_state
                .as_ref()
                .is_some_and(|state| state.files.contains_key(&file.path));
            if tracked {
                let state = plan.before_state.as_ref().expect("tracked implies state");
                let problems = state.verify_paths(project_dir, std::slice::from_ref(&file.path));
                if !problems.is_empty() {
                    if let Err(amend_err) =
                        amend_entry_with_current(project_dir, backup_root, &mut entries, &file.path)
                    {
                        return Err(GenError::blocked(format!(
                            "modified generated files block this operation (pass --force to discard edits): {}; additionally, recording the current file for rollback failed: {amend_err}",
                            problems.join("; ")
                        )));
                    }
                    rewrite_journal_amended(
                        project_dir,
                        &Journal {
                            phase: "applying".to_string(),
                            entries: entries.clone(),
                            state_existed,
                            state_link_target: state_link_target.clone(),
                        },
                    )?;
                    return Err(GenError::blocked(format!(
                        "modified generated files block this operation (pass --force to discard edits): {}",
                        problems.join("; ")
                    )));
                }
            } else {
                let full = project_dir.join(&file.path);
                match std::fs::symlink_metadata(&full) {
                    Ok(_) => {
                        if let Err(amend_err) = amend_entry_with_current(
                            project_dir,
                            backup_root,
                            &mut entries,
                            &file.path,
                        ) {
                            return Err(GenError::blocked(format!(
                                "file appeared at {} after planning (pass --force to discard edits); additionally, recording the current file for rollback failed: {amend_err}",
                                file.path
                            )));
                        }
                        rewrite_journal_amended(
                            project_dir,
                            &Journal {
                                phase: "applying".to_string(),
                                entries: entries.clone(),
                                state_existed,
                                state_link_target: state_link_target.clone(),
                            },
                        )?;
                        return Err(GenError::blocked(format!(
                            "file appeared at {} after planning (pass --force to discard edits)",
                            file.path
                        )));
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    Err(e) => return Err(GenError::io(format!("stat {}: {e}", full.display()))),
                }
            }
        }
        let staged = rendered_root.join(&file.path);
        let bytes = std::fs::read(&staged)
            .map_err(|e| GenError::io(format!("read staged {}: {e}", staged.display())))?;
        write_bytes_atomic(&project_dir.join(&file.path), &bytes)?;
    }
    for rel in delete_paths {
        crate::paths::validate_no_symlink_ancestors(project_dir, rel)?;
        if !plan.force
            && let Some(state) = &plan.before_state
        {
            let problems = state.verify_paths(project_dir, std::slice::from_ref(rel));
            if !problems.is_empty() {
                if let Err(amend_err) =
                    amend_entry_with_current(project_dir, backup_root, &mut entries, rel)
                {
                    return Err(GenError::blocked(format!(
                        "modified generated files block this operation (pass --force to discard edits): {}; additionally, recording the current file for rollback failed: {amend_err}",
                        problems.join("; ")
                    )));
                }
                rewrite_journal_amended(
                    project_dir,
                    &Journal {
                        phase: "applying".to_string(),
                        entries: entries.clone(),
                        state_existed,
                        state_link_target: state_link_target.clone(),
                    },
                )?;
                return Err(GenError::blocked(format!(
                    "modified generated files block this operation (pass --force to discard edits): {}",
                    problems.join("; ")
                )));
            }
        }
        let full = project_dir.join(rel);
        match std::fs::symlink_metadata(&full) {
            Ok(_) => {
                std::fs::remove_file(&full)
                    .map_err(|e| GenError::io(format!("delete {rel}: {e}")))?;
                prune_empty_parents(project_dir, rel)?;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(GenError::io(format!("stat {rel}: {e}"))),
        }
    }
    if !plan.force {
        match &plan.before_state {
            Some(before_state) => {
                let state_changed = match ProjectState::load(project_dir) {
                    Ok(current) => normalized_state(&current) != normalized_state(before_state),
                    Err(_) => true,
                };
                if state_changed {
                    let state_meta = std::fs::symlink_metadata(&state_full).ok();
                    if state_meta
                        .as_ref()
                        .is_some_and(|meta| meta.file_type().is_symlink())
                    {
                        let target = std::fs::read_link(&state_full)
                            .map(|target| target.to_string_lossy().into_owned())
                            .map_err(|e| {
                                GenError::io(format!("read state link during apply: {e}"))
                            })?;
                        rewrite_journal_amended(
                            project_dir,
                            &Journal {
                                phase: "applying".to_string(),
                                entries: entries.clone(),
                                state_existed: true,
                                state_link_target: Some(target),
                            },
                        )
                        .map_err(|e| {
                            GenError::io(format!(
                                "project state changed during apply and preserving it failed: {e}"
                            ))
                        })?;
                    } else {
                        preserve_state_bytes(project_dir, backup_root).map_err(|e| {
                            GenError::io(format!(
                                "project state changed during apply and preserving it failed: {e}"
                            ))
                        })?;
                    }
                    return Err(GenError::blocked(
                        "project state changed during apply (pass --force to discard edits)",
                    ));
                }
            }
            None => {
                if let Ok(meta) = state_full.symlink_metadata() {
                    if meta.file_type().is_symlink() {
                        let target = std::fs::read_link(&state_full)
                            .map(|target| target.to_string_lossy().into_owned())
                            .map_err(|e| {
                                GenError::io(format!("read state link during apply: {e}"))
                            })?;
                        rewrite_journal_amended(
                            project_dir,
                            &Journal {
                                phase: "applying".to_string(),
                                entries: entries.clone(),
                                state_existed: true,
                                state_link_target: Some(target),
                            },
                        )
                        .map_err(|e| {
                            GenError::io(format!(
                                "project state appeared during apply and preserving it failed: {e}"
                            ))
                        })?;
                    } else if meta.is_file() {
                        preserve_state_bytes(project_dir, backup_root).map_err(|e| {
                            GenError::io(format!(
                                "project state appeared during apply and preserving it failed: {e}"
                            ))
                        })?;
                        rewrite_journal_amended(
                            project_dir,
                            &Journal {
                                phase: "applying".to_string(),
                                entries: entries.clone(),
                                state_existed: true,
                                state_link_target: None,
                            },
                        )
                        .map_err(|e| {
                            GenError::io(format!(
                                "project state appeared during apply and preserving it failed: {e}"
                            ))
                        })?;
                    }
                    return Err(GenError::blocked(
                        "project state appeared during apply (pass --force to discard edits)",
                    ));
                }
            }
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
    if remove_dir_all_if_exists(staging).is_ok() {
        let _ = std::fs::remove_file(journal_path(project_dir));
    }
    Ok(())
}
