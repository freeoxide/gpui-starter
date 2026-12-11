use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Arc;

use crate::error::{GenError, GenResult};
use crate::manifest::{Manifest, Tier};
use crate::paths::derive_names;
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
    pub kept_paths: Vec<String>,
    pub warnings: Vec<String>,
    pub added_modules: Vec<String>,
    pub removed_modules: Vec<String>,
    pub new_state: ProjectState,
}

impl Plan {
    pub fn is_noop(&self) -> bool {
        self.writes.is_empty() && self.deletes.is_empty()
    }
}

pub struct Wizard {
    pub manifest: Manifest,
    pub manifest_bytes: Vec<u8>,
    pub source: Arc<dyn Source>,
    pub meta: ProjectMeta,
    pub project_dir: PathBuf,
    pub current: Option<ProjectState>,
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
            preset: preset.to_string(),
        };
        let mut requested = preset_requested(&manifest, preset)?;
        let extra = canonicalize(&manifest, extra_ids)?;
        requested.extend(extra);
        let _ = requested;
        Ok(Self {
            manifest,
            manifest_bytes,
            source,
            meta,
            project_dir,
            current: None,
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
            preset: preset.to_string(),
        };
        let _ = requested;
        Ok(Self {
            manifest,
            manifest_bytes,
            source,
            meta,
            project_dir,
            current: None,
        })
    }

    pub fn for_existing(
        manifest: Manifest,
        manifest_bytes: Vec<u8>,
        source: Arc<dyn Source>,
        project_dir: PathBuf,
    ) -> GenResult<Self> {
        let state = ProjectState::load(&project_dir)?;
        let meta = ProjectMeta {
            name: state.name.clone(),
            slug: state.slug.clone(),
            crate_name: state.crate_name.clone(),
            app_id: state.app_id.clone(),
            preset: state.preset.clone(),
        };
        Ok(Self {
            manifest,
            manifest_bytes,
            source,
            meta,
            project_dir,
            current: Some(state),
        })
    }

    pub fn initial_resolved(&self) -> BTreeSet<String> {
        match &self.current {
            Some(state) => state.resolved_modules.iter().cloned().collect(),
            None => match resolve(
                &self.manifest,
                &preset_requested(&self.manifest, &self.meta.preset).unwrap_or_default(),
            ) {
                Ok(resolution) => resolution.resolved,
                Err(_) => self.manifest.core_ids(),
            },
        }
    }

    fn current_requested(&self) -> BTreeSet<String> {
        match &self.current {
            Some(state) => state.requested_modules.iter().cloned().collect(),
            None => preset_requested(&self.manifest, &self.meta.preset).unwrap_or_default(),
        }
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

    pub fn plan_new(&self, extra_ids: &[String], options: PlanOptions) -> GenResult<Plan> {
        let mut requested = preset_requested(&self.manifest, &self.meta.preset)?;
        requested.extend(canonicalize(&self.manifest, extra_ids)?);
        let resolution = resolve(&self.manifest, &requested)?;
        self.build_plan("new", resolution, BTreeSet::new(), options, Some(requested))
    }

    pub fn plan_add(&self, ids: &[String], options: PlanOptions) -> GenResult<Plan> {
        let state = self
            .current
            .as_ref()
            .ok_or_else(|| GenError::usage("add requires an existing project"))?;
        let current_requested: BTreeSet<String> = state.requested_modules.iter().cloned().collect();
        let resolution = resolve_add(&self.manifest, &current_requested, ids)?;
        let before_tombstones = self.current_tombstones();
        let live = live_versions(&self.manifest, &resolution.resolved);
        let tombstones: BTreeSet<String> = before_tombstones.difference(&live).cloned().collect();
        self.build_plan("add", resolution, tombstones, options, None)
    }

    pub fn plan_remove(
        &self,
        ids: &[String],
        with_dependents: bool,
        options: PlanOptions,
    ) -> GenResult<Plan> {
        let state = self
            .current
            .as_ref()
            .ok_or_else(|| GenError::usage("remove requires an existing project"))?;
        let current_requested: BTreeSet<String> = state.requested_modules.iter().cloned().collect();
        let current_resolved: BTreeSet<String> = state.resolved_modules.iter().cloned().collect();
        let resolution = resolve_remove(
            &self.manifest,
            &current_requested,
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
        self.build_plan("remove", resolution, tombstones, options, None)
    }

    pub fn plan_regen(&self, options: PlanOptions) -> GenResult<Plan> {
        let state = self
            .current
            .as_ref()
            .ok_or_else(|| GenError::usage("regen requires an existing project"))?;
        let current_requested: BTreeSet<String> = state.requested_modules.iter().cloned().collect();
        let resolution = resolve(&self.manifest, &current_requested)?;
        let live = live_versions(&self.manifest, &resolution.resolved);
        let tombstones: BTreeSet<String> = self
            .current_tombstones()
            .difference(&live)
            .cloned()
            .collect();
        self.build_plan("regen", resolution, tombstones, options, None)
    }

    pub fn plan_desired(
        &self,
        desired_requested: &BTreeSet<String>,
        options: PlanOptions,
    ) -> GenResult<Plan> {
        if self.current.is_none() {
            let requested: BTreeSet<String> = desired_requested.clone();
            let resolution = resolve(&self.manifest, &requested)?;
            return self.build_plan("new", resolution, BTreeSet::new(), options, Some(requested));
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
        let dependents: BTreeSet<String> = self
            .current_requested()
            .union(&before_resolved)
            .cloned()
            .collect::<BTreeSet<String>>()
            .intersection(&removed)
            .cloned()
            .collect();
        let _ = dependents;
        let live = live_versions(&self.manifest, &resolution.resolved);
        let mut tombstones: BTreeSet<String> = self
            .current_tombstones()
            .difference(&live)
            .cloned()
            .collect();
        tombstones.extend(versions_of(&self.manifest, &removed));
        self.build_plan("set", resolution, tombstones, options, None)
    }

    fn build_plan(
        &self,
        action: &str,
        resolution: Resolution,
        tombstones_after: BTreeSet<String>,
        options: PlanOptions,
        _preset_requested_override: Option<BTreeSet<String>>,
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
                    if is_migration_file {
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
        if let Some(state) = &self.current
            && !options.force
        {
            let mut affected: Vec<String> = writes.iter().map(|f| f.path.clone()).collect();
            affected.extend(deletes.iter().cloned());
            affected.sort();
            affected.dedup();
            let problems = state.verify_paths(&self.project_dir, &affected);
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
        let kept_paths: Vec<String> = kept.keys().cloned().collect();
        if warnings.iter().any(|w| w.contains("unclaimed")) {
            warnings.retain(|w| !w.is_empty());
        }
        let new_state = ProjectState {
            schema: crate::state::SCHEMA_VERSION,
            generator_version: crate::state::GENERATOR_VERSION.to_string(),
            name: self.meta.name.clone(),
            slug: self.meta.slug.clone(),
            crate_name: self.meta.crate_name.clone(),
            app_id: self.meta.app_id.clone(),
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
            kept_paths,
            warnings,
            added_modules,
            removed_modules,
            new_state,
        })
    }
}
