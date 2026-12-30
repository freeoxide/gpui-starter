use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::{HashSet, VecDeque};

use gpui_kit::{AssetSource, Result, SharedString};

// why: an absolute $CARGO_MANIFEST_DIR path breaks rust-embed builds, so the folder is relative.
#[derive(rust_embed::RustEmbed)]
#[folder = "themes"]
struct ProjectAssets;

#[cfg(target_family = "wasm")]
#[derive(rust_embed::RustEmbed)]
#[folder = "assets"]
#[include = "app-icon/hicolor/64x64/apps/gpui-starter.png"]
#[include = "fonts/*.ttf"]
#[include = "fonts/*.otf"]
#[include = "icons/*.svg"]
struct WasmAssets;

gpui_kit::assets::icon_assets!(
    AppIcons,
    [
        AtSign,
        Ban,
        ChartNoAxesCombined,
        Image,
        Mic,
        RefreshCw,
        Save,
        Sparkles,
        Square
    ]
);

#[cfg(any(target_os = "windows", target_os = "linux"))]
#[derive(rust_embed::RustEmbed)]
#[folder = "assets/app-icon/hicolor"]
struct AppIconPngs;

#[cfg(any(target_os = "windows", target_os = "linux"))]
pub fn app_icon_png(size: u16) -> Option<image::RgbaImage> {
    let png = AppIconPngs::get(&format!("{size}x{size}/apps/gpui-starter.png"))?;
    image::load_from_memory(&png.data)
        .ok()
        .map(|img| img.into_rgba8())
}

// why: gpui 0.3.0 has no Wayland icon path; Wayland resolves it from the desktop entry.
#[cfg(target_os = "linux")]
pub fn window_icon() -> Option<std::sync::Arc<image::RgbaImage>> {
    app_icon_png(48).map(std::sync::Arc::new)
}

// why: the fonts folder's OFL license text makes fontdb error out, so embed only font files.
#[cfg(target_family = "wasm")]
pub fn embedded_font_bytes() -> Vec<Cow<'static, [u8]>> {
    WasmAssets::iter()
        .filter(|path| {
            (path.ends_with(".ttf") || path.ends_with(".otf")) && path.starts_with("fonts/")
        })
        .filter_map(|path| WasmAssets::get(&path).map(|file| file.data))
        .collect()
}

pub fn embedded_themes() -> Vec<(SharedString, String)> {
    ProjectAssets::iter()
        .filter(|path| path.ends_with(".json"))
        .filter_map(|path| {
            ProjectAssets::get(&path).map(|file| {
                (
                    SharedString::from(path.into_owned()),
                    String::from_utf8_lossy(&file.data).into_owned(),
                )
            })
        })
        .collect()
}

pub struct CombinedAssets {
    component: gpui_kit::assets::Assets,
}

impl CombinedAssets {
    pub fn new() -> Self {
        Self {
            #[cfg(not(target_family = "wasm"))]
            component: gpui_kit::assets::Assets,
            #[cfg(target_family = "wasm")]
            component: gpui_kit::assets::Assets::default(),
        }
    }
}

impl Default for CombinedAssets {
    fn default() -> Self {
        Self::new()
    }
}

impl AssetSource for CombinedAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        // why: debug rust-embed reads the live fs, so traversal segments must be rejected.
        if path.is_empty() || path.split('/').any(|seg| seg == "..") {
            return Ok(None);
        }
        if let Some(file) = ProjectAssets::get(path) {
            return Ok(Some(file.data));
        }
        // why: the kit source errors on a miss instead of returning None, so overlay icons go first.
        if let Some(bytes) = AppIcons.load(path)? {
            return Ok(Some(bytes));
        }
        #[cfg(target_family = "wasm")]
        if let Some(file) = WasmAssets::get(path) {
            return Ok(Some(file.data));
        }
        // why: GPUI probes paths it may not need, so a miss stays Ok(None) instead of failing render.
        match self.component.load(path) {
            Ok(Some(bytes)) => Ok(Some(bytes)),
            Ok(None) => {
                report_missing(path);
                Ok(None)
            }
            #[cfg(not(target_family = "wasm"))]
            Err(_) => {
                report_missing(path);
                Ok(None)
            }
            // why: the wasm fallback errors while a CDN download is pending, and GPUI retries on the error.
            #[cfg(target_family = "wasm")]
            Err(err) => Err(err),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        if path.split('/').any(|seg| seg == "..") {
            return Ok(Vec::new());
        }
        let mut entries: Vec<SharedString> = ProjectAssets::iter()
            .filter(|p| p.starts_with(path))
            .map(Into::into)
            .collect();
        let mut component_entries = self.component.list(path)?;
        entries.append(&mut component_entries);
        Ok(entries)
    }
}

const MAX_REPORTED_MISSING_ASSETS: usize = 256;

#[derive(Default)]
struct MissingAssetReports {
    paths: HashSet<String>,
    order: VecDeque<String>,
}

impl MissingAssetReports {
    fn insert(&mut self, path: String) -> bool {
        if self.paths.contains(&path) {
            return false;
        }
        if self.paths.len() == MAX_REPORTED_MISSING_ASSETS
            && let Some(oldest) = self.order.pop_front()
        {
            self.paths.remove(&oldest);
        }
        self.order.push_back(path.clone());
        self.paths.insert(path)
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.paths.len()
    }

    #[cfg(test)]
    fn contains(&self, path: &str) -> bool {
        self.paths.contains(path)
    }
}

thread_local! {
    static REPORTED_MISSING: RefCell<MissingAssetReports> =
        RefCell::new(MissingAssetReports::default());
}

fn report_missing(path: &str) {
    let first_time =
        REPORTED_MISSING.with(|reported| reported.borrow_mut().insert(path.to_owned()));
    if first_time {
        tracing::warn!("asset `{path}` is served by no asset source");
    }
}

#[cfg(test)]
#[path = "assets.test.rs"]
mod assets_test;
