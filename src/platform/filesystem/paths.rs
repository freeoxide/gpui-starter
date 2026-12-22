use std::path::{Path, PathBuf};

use directories::ProjectDirs;

use crate::errors::AppError;

pub fn project_dirs() -> Option<ProjectDirs> {
    ProjectDirs::from("com", "gpui-starter", "GPUI Starter")
}

#[derive(Clone, Debug)]
pub struct AppPaths {
    pub config_dir: PathBuf,
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub log_dir: PathBuf,
    pub runtime_dir: PathBuf,
    pub state_file: PathBuf,
}

impl AppPaths {
    pub fn new() -> Result<Self, AppError> {
        let home = std::env::var_os("GPUI_STARTER_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from);
        let (config_dir, data_dir, cache_dir) = if let Some(home) = home {
            (home.clone(), home.clone(), home)
        } else {
            let project_dirs = project_dirs().ok_or(AppError::PathInitialization)?;
            (
                project_dirs.config_dir().to_path_buf(),
                project_dirs.data_dir().to_path_buf(),
                project_dirs.cache_dir().to_path_buf(),
            )
        };
        let log_dir = data_dir.join("logs");
        let runtime_dir = cache_dir.join("runtime");
        let state_file = config_dir.join("state.json");

        for dir in [&config_dir, &data_dir, &cache_dir, &log_dir, &runtime_dir] {
            std::fs::create_dir_all(dir)?;
        }

        Ok(Self {
            config_dir,
            data_dir,
            cache_dir,
            log_dir,
            runtime_dir,
            state_file,
        })
    }

    #[cfg(target_family = "wasm")]
    pub fn fallback() -> Self {
        Self {
            config_dir: PathBuf::new(),
            data_dir: PathBuf::new(),
            cache_dir: PathBuf::new(),
            log_dir: PathBuf::new(),
            runtime_dir: PathBuf::new(),
            state_file: PathBuf::new(),
        }
    }
}

pub fn ensure_parent_dir(path: &Path) -> Result<(), AppError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    Ok(())
}
