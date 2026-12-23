use std::collections::BTreeMap;
use std::rc::Rc;

use gpui_kit::{AnyView, AnyWindowHandle, App, Bounds, Global, Pixels, SharedString, Window};

use super::layer_shell::FloatSurface;
use super::spec::{FloatLevel, FloatingSpec, FloatingWindowId};

pub(crate) type ViewFactory = Rc<dyn Fn(&mut Window, &mut App) -> AnyView>;

pub(crate) struct RegistryEntry {
    pub(crate) spec: FloatingSpec,
    pub(crate) bounds: Bounds<Pixels>,
    pub(crate) handle: FloatingHandle,
    pub(crate) build: ViewFactory,
    pub(crate) view: Option<AnyView>,
    pub(crate) surface: FloatSurface,
}

#[derive(Clone, Debug)]
pub enum FloatingHandle {
    Native(AnyWindowHandle),
    Overlay(FloatingWindowId),
}

impl FloatingHandle {
    pub fn native_window(&self, cx: &App) -> Option<AnyWindowHandle> {
        match self {
            FloatingHandle::Native(window) => Some(*window),
            FloatingHandle::Overlay(id) => cx
                .try_global::<FloatingWindowRegistry>()?
                .entries
                .get(id)
                .and_then(|entry| match &entry.handle {
                    FloatingHandle::Native(window) => Some(*window),
                    FloatingHandle::Overlay(_) => None,
                }),
        }
    }
}

#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct FloatingWindowEntry {
    pub id: FloatingWindowId,
    pub title: SharedString,
    pub level: FloatLevel,
    pub bounds: Bounds<Pixels>,
    pub handle: FloatingHandle,
    pub surface: FloatSurface,
}

pub(crate) struct OverlayPane {
    pub(crate) id: FloatingWindowId,
    pub(crate) title: SharedString,
    pub(crate) bounds: Bounds<Pixels>,
    pub(crate) chromeless: bool,
    pub(crate) focus: bool,
    pub(crate) view: AnyView,
}

#[derive(Default)]
pub struct FloatingWindowRegistry {
    entries: BTreeMap<FloatingWindowId, RegistryEntry>,
    #[cfg(not(target_family = "wasm"))]
    opening: BTreeMap<FloatingWindowId, u64>,
    #[cfg(not(target_family = "wasm"))]
    last_open_tag: u64,
}

impl Global for FloatingWindowRegistry {}

#[cfg(any(target_family = "wasm", test))]
pub(crate) fn set_entry(entry: RegistryEntry, cx: &mut App) {
    let id = entry.spec.id().clone();
    cx.default_global::<FloatingWindowRegistry>()
        .entries
        .insert(id, entry);
}

pub(crate) fn remove_entry(id: &FloatingWindowId, cx: &mut App) -> Option<RegistryEntry> {
    let registry = cx.default_global::<FloatingWindowRegistry>();
    #[cfg(not(target_family = "wasm"))]
    registry.opening.remove(id);
    registry.entries.remove(id)
}

#[cfg(not(target_family = "wasm"))]
pub(crate) fn begin_open(entry: RegistryEntry, cx: &mut App) -> u64 {
    let id = entry.spec.id().clone();
    let registry = cx.default_global::<FloatingWindowRegistry>();
    registry.last_open_tag += 1;
    let tag = registry.last_open_tag;
    registry.opening.insert(id.clone(), tag);
    registry.entries.insert(id, entry);
    tag
}

#[cfg(not(target_family = "wasm"))]
pub(crate) fn open_stands(id: &FloatingWindowId, tag: u64, cx: &App) -> bool {
    cx.try_global::<FloatingWindowRegistry>()
        .is_some_and(|registry| registry.opening.get(id) == Some(&tag))
}

#[cfg(not(target_family = "wasm"))]
pub(crate) fn land(
    id: &FloatingWindowId,
    window: AnyWindowHandle,
    surface: FloatSurface,
    cx: &mut App,
) {
    let registry = cx.default_global::<FloatingWindowRegistry>();
    registry.opening.remove(id);
    let Some(entry) = registry.entries.get_mut(id) else {
        return;
    };
    entry.handle = FloatingHandle::Native(window);
    entry.surface = surface;
}

fn reaches(entry: &RegistryEntry, handle: &FloatingHandle) -> bool {
    match handle {
        FloatingHandle::Native(window) => match &entry.handle {
            FloatingHandle::Native(open) => open.window_id() == window.window_id(),
            FloatingHandle::Overlay(_) => false,
        },
        FloatingHandle::Overlay(id) => entry.spec.id() == id,
    }
}

pub(crate) fn set_entry_level(handle: &FloatingHandle, level: FloatLevel, cx: &mut App) {
    cx.default_global::<FloatingWindowRegistry>()
        .entries
        .values_mut()
        .filter(|entry| reaches(entry, handle))
        .for_each(|entry| entry.spec.set_level(level));
}

pub(crate) fn overlay_panes(cx: &App) -> Vec<OverlayPane> {
    cx.try_global::<FloatingWindowRegistry>()
        .map(|registry| {
            registry
                .entries
                .values()
                .filter_map(|entry| match &entry.handle {
                    FloatingHandle::Overlay(_) => Some(OverlayPane {
                        id: entry.spec.id().clone(),
                        title: entry.spec.window_title(),
                        bounds: entry.bounds,
                        chromeless: entry.spec.is_chromeless(),
                        focus: entry.spec.is_focus(),
                        view: entry.view.clone()?,
                    }),
                    FloatingHandle::Native(_) => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn floating_snapshot(cx: &App) -> Vec<FloatingWindowEntry> {
    cx.try_global::<FloatingWindowRegistry>()
        .map(|registry| {
            registry
                .entries
                .values()
                .map(|entry| FloatingWindowEntry {
                    id: entry.spec.id().clone(),
                    title: entry.spec.window_title(),
                    level: entry.spec.float_level(),
                    bounds: entry.bounds,
                    handle: entry.handle.clone(),
                    surface: entry.surface,
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn is_open(id: &FloatingWindowId, cx: &App) -> bool {
    cx.try_global::<FloatingWindowRegistry>()
        .is_some_and(|registry| registry.entries.contains_key(id))
}

pub(crate) fn install_close_tracker(cx: &mut App) {
    cx.on_window_closed(|cx, window_id| {
        let stale: Vec<FloatingWindowId> = cx
            .default_global::<FloatingWindowRegistry>()
            .entries
            .iter()
            .filter(|(_, entry)| match &entry.handle {
                FloatingHandle::Native(handle) => handle.window_id() == window_id,
                FloatingHandle::Overlay(_) => false,
            })
            .map(|(id, _)| id.clone())
            .collect();
        if stale.is_empty() {
            return;
        }
        let registry = cx.default_global::<FloatingWindowRegistry>();
        for id in &stale {
            registry.entries.remove(id);
        }
    })
    .detach();
}

#[cfg(test)]
#[path = "registry.test.rs"]
mod registry_test;
