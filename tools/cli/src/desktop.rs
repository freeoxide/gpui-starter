use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use nsh_base::alert_dialog;
use nsh_core::element::Registry;
use nsh_core::file_dialog::{FileFilter, OpenDialog};
use nsh_core::prelude::*;
#[cfg(target_os = "linux")]
use nsh_platform_linux::{AppOptions, AppSource, Bundle, run_app, set_components, set_ui_sets};
#[cfg(target_os = "macos")]
use nsh_platform_macos::{AppOptions, AppSource, Bundle, run_app, set_components, set_ui_sets};
#[cfg(target_os = "windows")]
use nsh_platform_windows::{AppOptions, AppSource, Bundle, run_app, set_components, set_ui_sets};

use crate::apply;
use crate::cli::errln;
use crate::error::{GenError, GenResult};
use crate::icon::AppIcon;
use crate::manifest::{Manifest, ModuleDef, Tier, parse_manifest};
use crate::paths::{derive_names, validate_app_id};
use crate::plan::{PlanOptions, Wizard};
use crate::resolve::{canonicalize, preset_requested, resolve};
use crate::state::ProjectState;

const DEFAULT_NAME: &str = "my-app";
const WINDOW_TITLE: &str = "GPUI Starter";
const WINDOW_WIDTH: i32 = 920;
const WINDOW_HEIGHT: i32 = 680;

#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    New { parent: PathBuf },
    Existing { project: PathBuf },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Draft {
    pub name: String,
    pub target: Target,
    pub preset: String,
    pub requested: BTreeSet<String>,
    pub source: Option<PathBuf>,
    pub app_id: Option<String>,
    pub icon: Option<PathBuf>,
}

impl Draft {
    pub fn new_project(
        manifest: &Manifest,
        name: &str,
        parent: PathBuf,
        preset: &str,
        extra_ids: &[String],
        source: Option<PathBuf>,
    ) -> GenResult<Self> {
        let mut requested = preset_requested(manifest, preset)?;
        requested.extend(canonicalize(manifest, extra_ids)?);
        requested.extend(manifest.core_ids());
        Ok(Self {
            name: name.to_string(),
            target: Target::New { parent },
            preset: preset.to_string(),
            requested,
            source,
            app_id: None,
            icon: None,
        })
    }

    pub fn existing_project(
        manifest: &Manifest,
        project: PathBuf,
        extra_ids: &[String],
        source: Option<PathBuf>,
    ) -> GenResult<Self> {
        let state = ProjectState::load(&project)?;
        let mut requested: BTreeSet<String> = state
            .requested_modules
            .iter()
            .filter(|id| manifest.modules.contains_key(id.as_str()))
            .cloned()
            .collect();
        requested.extend(canonicalize(manifest, extra_ids)?);
        requested.extend(manifest.core_ids());
        Ok(Self {
            name: state.name,
            target: Target::Existing { project },
            preset: state.preset,
            requested,
            source,
            app_id: None,
            icon: None,
        })
    }

    pub fn project_dir(&self) -> GenResult<PathBuf> {
        match &self.target {
            Target::New { parent } => Ok(parent.join(crate::paths::slugify(&self.name)?)),
            Target::Existing { project } => Ok(project.clone()),
        }
    }

    pub fn select_preset(&mut self, manifest: &Manifest, preset: &str) -> GenResult<()> {
        self.requested = preset_requested(manifest, preset)?;
        self.requested.extend(manifest.core_ids());
        self.preset = preset.to_string();
        Ok(())
    }

    pub fn set_module(&mut self, module: &ModuleDef, selected: bool) {
        if module.tier == Tier::Core {
            return;
        }
        if selected {
            self.requested.insert(module.id.clone());
        } else {
            self.requested.remove(&module.id);
        }
    }

    fn set_app_id(&mut self, text: &str) {
        self.app_id = (!text.is_empty()).then(|| text.to_string());
    }

    fn default_app_id(&self) -> String {
        derive_names(&self.name)
            .map(|names| names.app_id)
            .unwrap_or_default()
    }

    pub fn apply(&self) -> GenResult<PathBuf> {
        let project = self.project_dir()?;
        apply::recover(&project)?;
        let source = crate::source::resolve_source(self.source.as_deref())?;
        let bytes = source.manifest_bytes()?;
        let manifest = parse_manifest(&bytes)?;
        let wizard = match &self.target {
            Target::New { .. } => {
                crate::cli::check_new_target(&project)?;
                Wizard::for_new_with_requested(
                    manifest,
                    bytes,
                    source,
                    &self.name,
                    &self.preset,
                    self.requested.clone(),
                    project.clone(),
                )?
                .with_identity(self.app_id.as_deref(), self.icon.as_deref())?
            }
            Target::Existing { .. } => {
                Wizard::for_existing(manifest, bytes, source, project.clone())?
            }
        };
        let plan = wizard.plan_desired(&self.requested, PlanOptions { force: false })?;
        if !plan.is_noop() {
            apply::apply_plan(&plan)?;
        }
        Ok(project)
    }
}

struct Launch {
    manifest: Manifest,
    draft: Draft,
}

static LAUNCH: OnceLock<Launch> = OnceLock::new();

fn launch() -> &'static Launch {
    LAUNCH.get_or_init(|| preview_launch().expect("the built-in template is valid"))
}

fn preview_launch() -> GenResult<Launch> {
    let manifest = parse_manifest(&crate::source::resolve_source(None)?.manifest_bytes()?)?;
    let draft = Draft::new_project(
        &manifest,
        DEFAULT_NAME,
        std::env::temp_dir(),
        "standard",
        &[],
        None,
    )?;
    Ok(Launch { manifest, draft })
}

fn text_of(path: Option<&Path>) -> String {
    path.map(|path| path.display().to_string())
        .unwrap_or_default()
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ModuleRow {
    pub id: String,
    pub label: String,
    pub experimental: bool,
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ModuleSection {
    pub title: String,
    pub modules: Vec<ModuleRow>,
}

impl From<&ModuleDef> for ModuleRow {
    fn from(module: &ModuleDef) -> Self {
        Self {
            id: module.id.clone(),
            label: module.label.clone(),
            experimental: module.is_experimental(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct LaunchForm {
    pub existing: bool,
    pub name: String,
    pub parent: String,
    pub app_id: String,
    pub icon: String,
    pub preset: String,
    pub requested: Vec<String>,
    pub sections: Vec<ModuleSection>,
    pub always_included: String,
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct Form {
    pub name: String,
    pub parent: String,
    pub app_id: String,
    pub icon: String,
    pub preset: String,
    pub requested: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct Inspection {
    pub project_dir: String,
    pub default_app_id: String,
    pub module_count: u32,
    pub automatic: Vec<AutomaticModule>,
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct AutomaticModule {
    pub id: String,
    pub needed_by: String,
}

impl Launch {
    fn form(&self) -> LaunchForm {
        let draft = &self.draft;
        let (existing, parent) = match &draft.target {
            Target::New { parent } => (false, parent),
            Target::Existing { project } => (true, project),
        };
        LaunchForm {
            existing,
            name: draft.name.clone(),
            parent: text_of(Some(parent)),
            app_id: draft.app_id.clone().unwrap_or_default(),
            icon: text_of(draft.icon.as_deref()),
            preset: draft.preset.clone(),
            requested: draft.requested.iter().cloned().collect(),
            sections: self
                .manifest
                .groups()
                .into_iter()
                .map(|group| ModuleSection {
                    title: group.title.to_string(),
                    modules: group.modules.into_iter().map(ModuleRow::from).collect(),
                })
                .collect(),
            always_included: self.manifest.labels(&self.manifest.core_ids()),
        }
    }

    fn draft_of(&self, form: Form) -> Draft {
        let mut draft = self.draft.clone();
        if let Target::New { parent } = &mut draft.target {
            *parent = PathBuf::from(form.parent);
            draft.name = form.name;
            draft.preset = form.preset;
            draft.set_app_id(&form.app_id);
            draft.icon = (!form.icon.is_empty()).then(|| PathBuf::from(form.icon));
        }
        draft.requested = form
            .requested
            .into_iter()
            .chain(self.manifest.core_ids())
            .collect();
        draft
    }

    fn inspect(&self, form: Form) -> Inspection {
        let draft = self.draft_of(form);
        let resolved = resolve(&self.manifest, &draft.requested).map_or_else(
            |_| draft.requested.clone(),
            |resolution| resolution.resolved,
        );
        Inspection {
            project_dir: text_of(draft.project_dir().ok().as_deref()),
            default_app_id: draft.default_app_id(),
            module_count: resolved.len() as u32,
            automatic: resolved
                .difference(&draft.requested)
                .map(|id| AutomaticModule {
                    id: id.clone(),
                    needed_by: self
                        .manifest
                        .labels(&self.manifest.dependents(&resolved, id)),
                })
                .collect(),
        }
    }

    fn check_name(&self, name: &str, parent: &str) -> GenResult<()> {
        if matches!(self.draft.target, Target::Existing { .. }) {
            return Ok(());
        }
        derive_names(name)?;
        crate::cli::check_target_is_free(&Path::new(parent).join(crate::paths::slugify(name)?))
    }
}

fn message_of<T>(result: GenResult<T>) -> String {
    let message = result.err().map(|error| error.message).unwrap_or_default();
    let mut letters = message.chars();
    letters
        .next()
        .map(|first| first.to_uppercase().chain(letters).collect())
        .unwrap_or_default()
}

#[module]
pub struct Generator;

#[module]
impl Generator {
    pub fn launch() -> LaunchForm {
        launch().form()
    }

    pub fn inspect(form: Form) -> Inspection {
        launch().inspect(form)
    }

    pub fn name_error(name: String, parent: String) -> String {
        message_of(launch().check_name(&name, &parent))
    }

    pub fn app_id_error(app_id: String) -> String {
        if app_id.is_empty() {
            return String::new();
        }
        message_of(validate_app_id(&app_id))
    }

    pub fn modules_error(requested: Vec<String>) -> String {
        let requested = requested.into_iter().collect();
        message_of(resolve(&launch().manifest, &requested))
    }

    pub fn preset_modules(preset: String) -> Vec<String> {
        let mut draft = launch().draft.clone();
        let _ = draft.select_preset(&launch().manifest, &preset);
        draft.requested.into_iter().collect()
    }

    pub async fn choose_folder() -> String {
        chosen(OpenDialog::folders()).await
    }

    pub async fn choose_icon() -> String {
        chosen(OpenDialog::files().filter(FileFilter::new("Icon", ["png", "svg"]))).await
    }

    pub async fn icon_error(path: String) -> String {
        if path.is_empty() {
            return String::new();
        }
        background(async move { message_of(AppIcon::load(Path::new(&path))) })
            .await
            .unwrap_or_else(|error| error.to_string())
    }

    pub async fn create(form: Form) -> Result<String, String> {
        let draft = launch().draft_of(form);
        match background(async move { draft.apply() }).await {
            Ok(Ok(path)) => Ok(path.display().to_string()),
            Ok(Err(error)) => Err(error.message),
            Err(error) => Err(error.to_string()),
        }
    }

    pub async fn reveal(path: String) {
        if let Err(error) = reveal_path(PathBuf::from(path)).await {
            report("show in folder", "Could not show the folder", error).await;
        }
    }
}

async fn chosen(dialog: OpenDialog) -> String {
    let paths = match pick_paths(dialog).await {
        Ok(paths) => paths.unwrap_or_default(),
        Err(error) => {
            report("open file dialog", "Could not open the file dialog", error).await;
            Vec::new()
        }
    };
    text_of(paths.first().map(PathBuf::as_path))
}

async fn report(context: &str, title: &'static str, error: String) {
    errln(format_args!("{context}: {error}"));
    let _ = alert_dialog()
        .title(title)
        .description(error)
        .action("ok", "OK")
        .close_on_escape(true)
        .show()
        .await;
}

fn screen() -> Bundle {
    Bundle::source(include_str!("../ui/bundle.js").to_string())
}

fn ui_sets() -> Vec<Registry> {
    vec![nsh_base::registry(), crate::registry()]
}

fn exit_status(code: impl Into<std::process::ExitCode>) -> i32 {
    i32::from(code.into() != std::process::ExitCode::SUCCESS)
}

pub fn run(manifest: Manifest, draft: Draft) -> GenResult<i32> {
    LAUNCH
        .set(Launch { manifest, draft })
        .map_err(|_| GenError::usage("desktop app already running"))?;
    set_ui_sets(ui_sets());
    set_components(crate::native_controls::register_components);
    let code = run_app(
        AppSource::Bundle(screen()),
        AppOptions {
            app_id: "com.freeoxide.gpui-starter-cli".to_string(),
            title: WINDOW_TITLE.to_string(),
            size: (WINDOW_WIDTH, WINDOW_HEIGHT),
            ..AppOptions::default()
        },
    );
    Ok(exit_status(code))
}

pub struct IdentityFlags<'a> {
    pub app_id: Option<&'a str>,
    pub icon: Option<&'a Path>,
}

pub fn draft_for(
    manifest: &Manifest,
    name: Option<&str>,
    preset: &str,
    extra_ids: &[String],
    project: Option<&Path>,
    source: Option<PathBuf>,
    identity: IdentityFlags,
) -> GenResult<Draft> {
    let here = std::env::current_dir()?;
    let project = project.unwrap_or(&here);
    if crate::state::state_path(project).exists() {
        if identity.app_id.is_some() || identity.icon.is_some() {
            return Err(GenError::usage(
                "--app-id and --icon apply to new projects; use regen to change this one",
            ));
        }
        return Draft::existing_project(manifest, project.to_path_buf(), extra_ids, source);
    }
    if project != here {
        return Err(GenError::usage(format!(
            "no generated project at {}; run app without --project to create one",
            project.display()
        )));
    }
    let mut draft = Draft::new_project(
        manifest,
        name.unwrap_or(DEFAULT_NAME),
        here,
        preset,
        extra_ids,
        source,
    )?;
    draft.app_id = identity.app_id.map(str::to_string);
    draft.icon = identity.icon.map(Path::to_path_buf);
    Ok(draft)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest() -> Manifest {
        parse_manifest(include_bytes!("../../../modules.toml")).unwrap()
    }

    fn draft(parent: PathBuf) -> Draft {
        Draft::new_project(&manifest(), "My App", parent, "minimal", &[], None).unwrap()
    }

    #[test]
    fn a_new_project_goes_in_a_slug_folder_under_the_parent() {
        let parent = PathBuf::from("projects");
        assert_eq!(
            draft(parent.clone()).project_dir().unwrap(),
            parent.join("my-app")
        );
    }

    #[test]
    fn an_empty_name_is_refused() {
        let launch = Launch {
            manifest: manifest(),
            draft: draft(PathBuf::from("projects")),
        };
        assert!(launch.check_name("", "projects").is_err());
        assert!(launch.check_name("my-app", "projects").is_ok());
    }

    #[test]
    fn core_modules_stay_selected() {
        let manifest = manifest();
        let mut draft = draft(PathBuf::from("projects"));
        for id in manifest.core_ids() {
            draft.set_module(&manifest.modules[&id], false);
            assert!(draft.requested.contains(&id));
        }
    }

    #[test]
    fn choosing_a_preset_replaces_the_module_choice() {
        let manifest = manifest();
        let mut draft = draft(PathBuf::from("projects"));
        draft.set_module(&manifest.modules["music"], true);
        draft.select_preset(&manifest, "minimal").unwrap();
        assert!(!draft.requested.contains("music"));
        draft.select_preset(&manifest, "full").unwrap();
        assert!(draft.requested.contains("music"));
    }

    fn scratch(label: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("gpui-starter-app-{label}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn an_empty_bundle_id_field_means_the_default_id() {
        let root = scratch("default-id");
        let mut draft = draft(root.clone());
        draft.set_app_id("org.acme.notes");
        draft.set_app_id("");
        assert_eq!(draft.app_id, None);
        assert_eq!(draft.default_app_id(), "com.example.my-app");
        let project = draft.apply().unwrap();
        let state = ProjectState::load(&project).unwrap();
        assert_eq!(state.app_id, "com.example.my-app");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_custom_bundle_id_and_icon_reach_the_project() {
        let root = scratch("identity");
        let source = root.join("logo.svg");
        std::fs::write(
            &source,
            include_bytes!("../../../assets/app-icon/gpui-starter.svg"),
        )
        .unwrap();
        let mut draft = draft(root.clone());
        draft.set_app_id("org.acme.notes");
        draft.icon = Some(source.clone());
        let project = draft.apply().unwrap();
        let state = ProjectState::load(&project).unwrap();
        assert_eq!(state.app_id, "org.acme.notes");
        let flags = IdentityFlags {
            app_id: Some("org.acme.other"),
            icon: None,
        };
        let manifest = manifest();
        let reopened = draft_for(
            &manifest,
            None,
            "standard",
            &[],
            Some(&project),
            None,
            flags,
        );
        assert!(reopened.is_err());
        assert_eq!(state.icon.as_deref(), Some("assets/app-icon/source.svg"));
        assert_eq!(
            std::fs::read(project.join("assets/app-icon/source.svg")).unwrap(),
            std::fs::read(&source).unwrap()
        );
        for file in ["my-app.icns", "my-app.ico"] {
            assert!(project.join("assets/app-icon").join(file).is_file());
        }
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_bad_bundle_id_is_refused() {
        let root = scratch("bad-id");
        let mut draft = draft(root.clone());
        draft.set_app_id("notes");
        assert!(draft.apply().is_err());
        assert!(!draft.project_dir().unwrap().exists());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn applying_creates_then_updates_a_project() {
        let manifest = manifest();
        let root = std::env::temp_dir().join(format!("gpui-starter-app-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let project = draft(root.clone()).apply().unwrap();
        assert!(project.join("Cargo.toml").is_file());
        assert!(draft(root.clone()).apply().is_err());

        let mut existing = Draft::existing_project(&manifest, project.clone(), &[], None).unwrap();
        existing.set_module(&manifest.modules["music"], true);
        existing.apply().unwrap();
        let state = ProjectState::load(&project).unwrap();
        assert!(state.requested_modules.contains(&"music".to_string()));
        std::fs::remove_dir_all(&root).unwrap();
    }

    fn time_call<T>(label: &str, mut call: impl FnMut() -> T) {
        const RUNS: u32 = 500;
        std::hint::black_box(call());
        let started = std::time::Instant::now();
        for _ in 0..RUNS {
            std::hint::black_box(call());
        }
        println!("{label}: {:?}", started.elapsed() / RUNS);
    }

    #[test]
    #[ignore = "timing probe: run alone with --release --nocapture"]
    fn time_the_calls_the_window_makes() {
        let parent = std::env::temp_dir().display().to_string();
        time_call("parse_manifest", manifest);
        time_call("preview_launch", preview_launch);
        time_call("screen", screen);
        time_call("ui_sets", ui_sets);
        time_call("launch", Generator::launch);
        for preset in ["minimal", "standard", "full"] {
            let form = Form {
                name: DEFAULT_NAME.to_string(),
                parent: parent.clone(),
                app_id: String::new(),
                icon: String::new(),
                preset: preset.to_string(),
                requested: Generator::preset_modules(preset.to_string()),
            };
            println!("{preset}: {} requested", form.requested.len());
            time_call("inspect", || Generator::inspect(form.clone()));
            time_call("modules_error", || {
                Generator::modules_error(form.requested.clone())
            });
            time_call("preset_modules", || {
                Generator::preset_modules(preset.to_string())
            });
            time_call("create, part on the UI thread", || {
                launch().draft_of(form.clone())
            });
        }
        time_call("name_error", || {
            Generator::name_error(DEFAULT_NAME.to_string(), parent.clone())
        });
        time_call("app_id_error", || {
            Generator::app_id_error("org.acme.notes".to_string())
        });
        let icon =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/app-icon/gpui-starter.svg");
        time_call("icon_error, background part", || AppIcon::load(&icon));
    }

    #[component]
    fn FailingFileRequests() -> impl IntoElement {
        spawn(async {
            chosen(OpenDialog::folders()).await;
            Generator::reveal("relative".to_string()).await;
        });
        view()
    }

    #[test]
    fn a_dialog_or_folder_that_cannot_open_raises_an_alert() {
        let mut app = nsh_testing::Headless::start(nsh_engine::EngineConfig::new(
            nsh_testing::windowed_root::<FailingFileRequests>(),
        ))
        .unwrap();
        app.answer_dialogs_myself();
        for title in [
            "Could not open the file dialog",
            "Could not show the folder",
        ] {
            app.idle(std::time::Duration::from_millis(100)).unwrap();
            let shown = app.pending_dialog().unwrap();
            assert_eq!(shown.title.as_deref(), Some(title));
            assert!(
                shown
                    .message
                    .as_deref()
                    .is_some_and(|text| !text.is_empty())
            );
            app.answer_dialog(nsh_testing::DialogAnswer::Press("OK".to_string()))
                .unwrap();
        }
        assert!(app.pending_dialog().is_none());
    }

    #[test]
    fn the_screen_renders_and_validates_bundle_id() {
        let root = scratch("screen-render");
        let mut start = draft(root);
        start.set_app_id("notes");
        let _ = LAUNCH.set(Launch {
            manifest: manifest(),
            draft: start,
        });
        let mut app = nsh_testing::Headless::start(nsh_engine::EngineConfig {
            ui_sets: ui_sets(),
            ..nsh_engine::EngineConfig::new(screen())
        })
        .unwrap();
        app.set_viewport(nsh_core::Size {
            width: nsh_core::Points(WINDOW_WIDTH as f32),
            height: nsh_core::Points(WINDOW_HEIGHT as f32),
        })
        .unwrap();
        app.wait_for("gpui-starter init").unwrap();
        app.wait_for("Project name").unwrap();
        app.wait_for("Bundle ID").unwrap();
        app.wait_for("5 modules").unwrap();
    }

    #[test]
    #[ignore = "why: nsh-testing headless cannot target opaque native OS text fields"]
    fn the_screen_picks_modules_and_creates_the_project() {
        let root = scratch("screen");
        let mut start = draft(root.clone());
        start.set_app_id("notes");
        assert!(
            LAUNCH
                .set(Launch {
                    manifest: manifest(),
                    draft: start,
                })
                .is_ok()
        );
        let mut app = nsh_testing::Headless::start(nsh_engine::EngineConfig {
            ui_sets: ui_sets(),
            ..nsh_engine::EngineConfig::new(screen())
        })
        .unwrap();
        app.set_viewport(nsh_core::Size {
            width: nsh_core::Points(WINDOW_WIDTH as f32),
            height: nsh_core::Points(WINDOW_HEIGHT as f32),
        })
        .unwrap();
        app.wait_for(&message_of(validate_app_id("notes"))).unwrap();
        app.clear("id:app-id").unwrap();
        app.type_text("id:app-id", "org.acme.screen").unwrap();
        app.wait_for_gone(
            &message_of(validate_app_id("notes")),
            std::time::Duration::from_secs(5),
        )
        .unwrap();
        app.wait_for("5 modules").unwrap();
        app.press("Standard").unwrap();
        app.wait_for("16 modules").unwrap();
        app.press("Minimal").unwrap();
        app.wait_for("5 modules").unwrap();
        app.press("Query DevTools V2").unwrap();
        app.wait_for("needed by Query DevTools V2").unwrap();
        app.wait_for("8 modules").unwrap();
        app.press("Create project").unwrap();
        let project = root.join("my-app");
        let saved = format!("Saved to {}. Next: cargo run", project.display());
        while app.wait_for(&saved).is_err() {
            app.wait_for("Writing files").unwrap();
        }
        let state = ProjectState::load(&project).unwrap();
        assert_eq!(state.app_id, "org.acme.screen");
        assert!(
            state
                .resolved_modules
                .contains(&"query-playground".to_string())
        );
        app.clear("id:name").unwrap();
        app.wait_for(&message_of(derive_names(""))).unwrap();
        app.type_text("id:name", "my-app").unwrap();
        app.wait_for(&message_of(crate::cli::check_new_target(&project)))
            .unwrap();
        std::fs::remove_dir_all(&root).unwrap();
    }
}
