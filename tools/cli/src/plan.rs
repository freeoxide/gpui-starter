use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::error::{GenError, GenResult};
use crate::icon::AppIcon;
use crate::manifest::{Manifest, Tier};
use crate::paths::{derive_names, validate_app_id, validate_app_name};
use crate::render::{ProjectMeta, RenderedFile, render_all};
use crate::resolve::{
    Resolution, canonicalize, preset_requested, resolve, resolve_add, resolve_remove,
};
use crate::source::Source;
use crate::state::{FileEntry, ProjectState, hash_bytes};

#[derive(Debug, Clone, Copy)]
pub struct PlanOptions {
    pub force: bool,
}

#[derive(Debug, Clone)]
pub struct Plan {
    pub action: String,
    pub project_dir: PathBuf,
    pub meta: ProjectMeta,
    pub before_state: Option<ProjectState>,
    pub requested_after: BTreeSet<String>,
    pub resolved_after: BTreeSet<String>,
    pub tombstones_after: BTreeSet<String>,
    pub writes: Vec<RenderedFile>,
    pub deletes: Vec<String>,
    pub warnings: Vec<String>,
    pub added_modules: Vec<String>,
    pub removed_modules: Vec<String>,
    pub force: bool,
    pub new_state: ProjectState,
}

impl Plan {
    pub fn is_noop(&self) -> bool {
        self.writes.is_empty()
            && self.deletes.is_empty()
            && self.before_state.as_ref() == Some(&self.new_state)
    }
}

pub struct Wizard {
    pub manifest: Manifest,
    pub manifest_bytes: Vec<u8>,
    pub source: Arc<dyn Source>,
    pub meta: ProjectMeta,
    pub project_dir: PathBuf,
    pub current: Option<ProjectState>,
    pub initial_requested: BTreeSet<String>,
}

fn live_versions(manifest: &Manifest, resolved: &BTreeSet<String>) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for module in manifest.modules.values() {
        if resolved.contains(&module.id) {
            for migration in &module.migrations {
                out.insert(migration.version.clone());
            }
        }
    }
    out
}

fn versions_of(manifest: &Manifest, ids: &BTreeSet<String>) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for id in ids {
        if let Some(module) = manifest.modules.get(id) {
            for migration in &module.migrations {
                out.insert(migration.version.clone());
            }
        }
    }
    out
}

impl Wizard {
    pub fn for_new(
        manifest: Manifest,
        manifest_bytes: Vec<u8>,
        source: Arc<dyn Source>,
        name: &str,
        preset: &str,
        extra_ids: &[String],
        project_dir: PathBuf,
    ) -> GenResult<Self> {
        let names = derive_names(name)?;
        let meta = ProjectMeta {
            name: name.trim().to_string(),
            slug: names.slug,
            crate_name: names.crate_name,
            app_id: names.app_id,
            icon: None,
            preset: preset.to_string(),
        };
        let mut requested = preset_requested(&manifest, preset)?;
        let extra = canonicalize(&manifest, extra_ids)?;
        requested.extend(extra);
        Ok(Self {
            manifest,
            manifest_bytes,
            source,
            meta,
            project_dir,
            current: None,
            initial_requested: requested,
        })
    }

    pub fn for_new_with_requested(
        manifest: Manifest,
        manifest_bytes: Vec<u8>,
        source: Arc<dyn Source>,
        name: &str,
        preset: &str,
        requested: BTreeSet<String>,
        project_dir: PathBuf,
    ) -> GenResult<Self> {
        let names = derive_names(name)?;
        let meta = ProjectMeta {
            name: name.trim().to_string(),
            slug: names.slug,
            crate_name: names.crate_name,
            app_id: names.app_id,
            icon: None,
            preset: preset.to_string(),
        };
        Ok(Self {
            manifest,
            manifest_bytes,
            source,
            meta,
            project_dir,
            current: None,
            initial_requested: requested,
        })
    }

    pub fn for_existing(
        manifest: Manifest,
        manifest_bytes: Vec<u8>,
        source: Arc<dyn Source>,
        project_dir: PathBuf,
    ) -> GenResult<Self> {
        let state = ProjectState::load(&project_dir)?;
        validate_app_name(&state.name)?;
        validate_app_id(&state.app_id)?;
        let icon = state
            .icon
            .as_deref()
            .map(|icon| {
                AppIcon::load(&project_dir.join(crate::paths::validate_relative_path(icon)?))
            })
            .transpose()?;
        let meta = ProjectMeta {
            name: state.name.clone(),
            slug: state.slug.clone(),
            crate_name: state.crate_name.clone(),
            app_id: state.app_id.clone(),
            icon,
            preset: state.preset.clone(),
        };
        let initial_requested = state.requested_modules.iter().cloned().collect();
        Ok(Self {
            manifest,
            manifest_bytes,
            source,
            meta,
            project_dir,
            current: Some(state),
            initial_requested,
        })
    }

    pub fn with_identity(mut self, app_id: Option<&str>, icon: Option<&Path>) -> GenResult<Self> {
        if let Some(app_id) = app_id {
            validate_app_id(app_id)?;
            self.meta.app_id = app_id.to_string();
        }
        if let Some(icon) = icon {
            self.meta.icon = Some(AppIcon::load(icon)?);
        }
        Ok(self)
    }

    pub fn add_initial_requested(&mut self, extra_ids: &[String]) -> GenResult<()> {
        let extra = canonicalize(&self.manifest, extra_ids)?;
        self.initial_requested.extend(extra);
        Ok(())
    }

    fn current_resolved(&self) -> BTreeSet<String> {
        match &self.current {
            Some(state) => state.resolved_modules.iter().cloned().collect(),
            None => BTreeSet::new(),
        }
    }

    fn current_tombstones(&self) -> BTreeSet<String> {
        match &self.current {
            Some(state) => state.migration_tombstones.iter().cloned().collect(),
            None => BTreeSet::new(),
        }
    }

    pub fn plan_new(&self, options: PlanOptions) -> GenResult<Plan> {
        let resolution = resolve(&self.manifest, &self.initial_requested)?;
        self.build_plan("new", resolution, BTreeSet::new(), options)
    }

    pub fn plan_add(&self, ids: &[String], options: PlanOptions) -> GenResult<Plan> {
        if self.current.is_none() {
            return Err(GenError::usage("add requires an existing project"));
        }
        let resolution = resolve_add(&self.manifest, &self.initial_requested, ids)?;
        let before_tombstones = self.current_tombstones();
        let live = live_versions(&self.manifest, &resolution.resolved);
        let tombstones: BTreeSet<String> = before_tombstones.difference(&live).cloned().collect();
        self.build_plan("add", resolution, tombstones, options)
    }

    pub fn plan_remove(
        &self,
        ids: &[String],
        with_dependents: bool,
        options: PlanOptions,
    ) -> GenResult<Plan> {
        if self.current.is_none() {
            return Err(GenError::usage("remove requires an existing project"));
        }
        let current_resolved = self.current_resolved();
        let resolution = resolve_remove(
            &self.manifest,
            &self.initial_requested,
            &current_resolved,
            ids,
            with_dependents,
        )?;
        let removed: BTreeSet<String> = current_resolved
            .difference(&resolution.resolved)
            .cloned()
            .collect();
        let live = live_versions(&self.manifest, &resolution.resolved);
        let mut tombstones: BTreeSet<String> = self
            .current_tombstones()
            .difference(&live)
            .cloned()
            .collect();
        tombstones.extend(versions_of(&self.manifest, &removed));
        self.build_plan("remove", resolution, tombstones, options)
    }

    pub fn plan_regen(&self, options: PlanOptions) -> GenResult<Plan> {
        if self.current.is_none() {
            return Err(GenError::usage("regen requires an existing project"));
        }
        let resolution = resolve(&self.manifest, &self.initial_requested)?;
        let live = live_versions(&self.manifest, &resolution.resolved);
        let tombstones: BTreeSet<String> = self
            .current_tombstones()
            .difference(&live)
            .cloned()
            .collect();
        self.build_plan("regen", resolution, tombstones, options)
    }

    pub fn plan_desired(
        &self,
        desired_requested: &BTreeSet<String>,
        options: PlanOptions,
    ) -> GenResult<Plan> {
        if self.current.is_none() {
            let requested: BTreeSet<String> = desired_requested.clone();
            let resolution = resolve(&self.manifest, &requested)?;
            return self.build_plan("new", resolution, BTreeSet::new(), options);
        }
        let resolution = resolve(&self.manifest, desired_requested)?;
        let before_resolved = self.current_resolved();
        let removed: BTreeSet<String> = before_resolved
            .difference(&resolution.resolved)
            .cloned()
            .collect();
        for id in &removed {
            if self
                .manifest
                .modules
                .get(id)
                .is_some_and(|m| m.tier == Tier::Core)
            {
                return Err(GenError::resolution(format!(
                    "module {id} is core and cannot be removed"
                )));
            }
        }
        let live = live_versions(&self.manifest, &resolution.resolved);
        let mut tombstones: BTreeSet<String> = self
            .current_tombstones()
            .difference(&live)
            .cloned()
            .collect();
        tombstones.extend(versions_of(&self.manifest, &removed));
        self.build_plan("set", resolution, tombstones, options)
    }

    fn build_plan(
        &self,
        action: &str,
        resolution: Resolution,
        tombstones_after: BTreeSet<String>,
        options: PlanOptions,
    ) -> GenResult<Plan> {
        let (rendered, mut warnings) = render_all(
            &self.manifest,
            &self.manifest_bytes,
            self.source.as_ref(),
            &self.meta,
            &resolution.resolved,
            &tombstones_after,
        )?;
        let rendered_map: BTreeMap<String, RenderedFile> = rendered
            .iter()
            .map(|f| (f.path.clone(), f.clone()))
            .collect();
        let before_resolved = self.current_resolved();
        let added_modules: Vec<String> = resolution
            .resolved
            .difference(&before_resolved)
            .cloned()
            .collect();
        let removed_modules_set: BTreeSet<String> = before_resolved
            .difference(&resolution.resolved)
            .cloned()
            .collect();
        let removed_modules: Vec<String> = removed_modules_set.iter().cloned().collect();
        let mut kept: BTreeMap<String, FileEntry> = BTreeMap::new();
        let mut deletes: Vec<String> = Vec::new();
        let cfg_driven = crate::render::is_cfg_driven(self.source.as_ref())?;
        if let Some(state) = &self.current {
            for (path, entry) in &state.files {
                if rendered_map.contains_key(path) {
                    continue;
                }
                let full = self.project_dir.join(path);
                let exists_file = std::fs::symlink_metadata(&full)
                    .map(|m| m.is_file() && !m.file_type().is_symlink())
                    .unwrap_or(false);
                if !exists_file {
                    deletes.push(path.clone());
                    continue;
                }
                let mut keep_owner: Option<String> = None;
                if let Some(module_id) = entry.owner.strip_prefix("tombstone:") {
                    keep_owner = Some(format!("tombstone:{module_id}"));
                } else if removed_modules_set.contains(&entry.owner) {
                    let is_migration_file =
                        self.manifest
                            .modules
                            .get(&entry.owner)
                            .is_some_and(|module| {
                                module.migrations.iter().any(|migration| {
                                    migration.file.as_deref() == Some(path.as_str())
                                })
                            });
                    if is_migration_file && !cfg_driven {
                        keep_owner = Some(format!("tombstone:{}", entry.owner));
                    }
                }
                match keep_owner {
                    Some(owner) => {
                        kept.insert(
                            path.clone(),
                            FileEntry {
                                sha256: entry.sha256.clone(),
                                owner,
                            },
                        );
                    }
                    None => deletes.push(path.clone()),
                }
            }
        }
        deletes.sort();
        deletes.dedup();
        let mut writes: Vec<RenderedFile> = Vec::new();
        for file in &rendered {
            let full = self.project_dir.join(&file.path);
            let metadata = std::fs::symlink_metadata(&full);
            if file.owner == "user" {
                let present = metadata
                    .as_ref()
                    .map(|meta| meta.is_file() && !meta.file_type().is_symlink())
                    .unwrap_or(false);
                if present {
                    continue;
                }
                writes.push(file.clone());
                continue;
            }
            let unchanged = match &metadata {
                Ok(meta) if meta.is_file() && !meta.file_type().is_symlink() => {
                    match std::fs::read(&full) {
                        Ok(existing) => hash_bytes(&existing) == hash_bytes(&file.bytes),
                        Err(_) => false,
                    }
                }
                _ => false,
            };
            if !unchanged {
                writes.push(file.clone());
            }
        }
        let mut affected_paths: Vec<String> = writes.iter().map(|f| f.path.clone()).collect();
        affected_paths.extend(deletes.iter().cloned());
        affected_paths.sort();
        affected_paths.dedup();
        for rel in &affected_paths {
            crate::paths::validate_no_symlink_ancestors(&self.project_dir, rel)?;
        }
        if let Some(state) = &self.current
            && !options.force
        {
            let problems = state.verify_paths(&self.project_dir, &affected_paths);
            if !problems.is_empty() {
                return Err(GenError::blocked(format!(
                    "modified generated files block this operation (pass --force to discard edits): {}",
                    problems.join("; ")
                )));
            }
        }
        let mut new_files: BTreeMap<String, FileEntry> = BTreeMap::new();
        for file in &rendered {
            if file.owner == "user" {
                continue;
            }
            new_files.insert(
                file.path.clone(),
                FileEntry {
                    sha256: hash_bytes(&file.bytes),
                    owner: file.owner.clone(),
                },
            );
        }
        for (path, entry) in &kept {
            new_files
                .entry(path.clone())
                .or_insert_with(|| entry.clone());
        }
        warnings.retain(|w| !w.is_empty());
        let new_state = ProjectState {
            schema: crate::state::SCHEMA_VERSION,
            generator_version: crate::state::GENERATOR_VERSION.to_string(),
            name: self.meta.name.clone(),
            slug: self.meta.slug.clone(),
            crate_name: self.meta.crate_name.clone(),
            app_id: self.meta.app_id.clone(),
            icon: self
                .meta
                .icon
                .as_ref()
                .map(|icon| icon.source_path().to_string()),
            preset: self.meta.preset.clone(),
            requested_modules: resolution.requested.iter().cloned().collect(),
            resolved_modules: resolution.resolved.iter().cloned().collect(),
            files: new_files,
            migration_tombstones: tombstones_after.iter().cloned().collect(),
        };
        Ok(Plan {
            action: action.to_string(),
            project_dir: self.project_dir.clone(),
            meta: self.meta.clone(),
            before_state: self.current.clone(),
            requested_after: resolution.requested,
            resolved_after: resolution.resolved,
            tombstones_after,
            writes,
            deletes,
            warnings,
            added_modules,
            removed_modules,
            force: options.force,
            new_state,
        })
    }
}
