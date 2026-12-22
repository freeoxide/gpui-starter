use std::collections::BTreeSet;
use std::io::{BufRead, IsTerminal};
use std::path::{Path, PathBuf};

use crate::apply;
use crate::error::{GenError, GenResult};
use crate::manifest::{Manifest, Tier, parse_manifest};
use crate::plan::{Plan, PlanOptions, Wizard};
use crate::state::{ProjectState, state_path};

#[derive(Debug, Default)]
struct Cli {
    command: Option<String>,
    positional: Vec<String>,
    preset: Option<String>,
    features: Vec<String>,
    project: Option<PathBuf>,
    source: Option<PathBuf>,
    dry_run: bool,
    yes: bool,
    force: bool,
    with_dependents: bool,
    json: bool,
    tui: bool,
    help: bool,
    version: bool,
}

const USAGE: &str = "usage: create-gpui-starter <new|add|remove|list|status|regen|wizard> [options]\n  new <name> [--preset minimal|standard|full] [--features a,b] [--project DIR] [--source DIR] [--dry-run] [--yes] [--force] [--json]\n  add <module>... [--project DIR] [--source DIR] [--dry-run] [--yes] [--force] [--json]\n  remove <module>... [--project DIR] [--with-dependents] [--dry-run] [--yes] [--force] [--json]\n  list [--project DIR] [--source DIR] [--json]\n  status [--project DIR] [--json]\n  regen [--project DIR] [--source DIR] [--dry-run] [--yes] [--force] [--json]\n  wizard [name] [--preset minimal|standard|full] [--features a,b] [--project DIR] [--source DIR] [--dry-run] [--yes] [--force] [--json] (requires the tui feature)";

fn outln(args: std::fmt::Arguments<'_>) {
    use std::io::Write;
    let mut stdout = std::io::stdout().lock();
    if writeln!(stdout, "{args}").is_err() {
        std::process::exit(0);
    }
}

fn errln(args: std::fmt::Arguments<'_>) {
    use std::io::Write;
    let mut stderr = std::io::stderr().lock();
    let _ = writeln!(stderr, "{args}");
}

macro_rules! println {
    ($($arg:tt)*) => {
        $crate::cli::outln(format_args!($($arg)*))
    };
}

macro_rules! eprintln {
    ($($arg:tt)*) => {
        $crate::cli::errln(format_args!($($arg)*))
    };
}

fn errtext(args: std::fmt::Arguments<'_>) {
    use std::io::Write;
    let mut stderr = std::io::stderr().lock();
    let _ = write!(stderr, "{args}");
    let _ = stderr.flush();
}

macro_rules! eprint {
    ($($arg:tt)*) => {
        $crate::cli::errtext(format_args!($($arg)*))
    };
}

fn split_values(text: &str) -> Vec<String> {
    text.split(',')
        .map(|part| part.trim().to_string())
        .filter(|part| !part.is_empty())
        .collect()
}

fn parse_args(args: &[String]) -> GenResult<Cli> {
    let mut cli = Cli::default();
    let mut index = 0usize;
    while index < args.len() {
        let arg = &args[index];
        let (flag, inline_value) = match arg.split_once('=') {
            Some((name, value)) if name.starts_with("--") => {
                (name.to_string(), Some(value.to_string()))
            }
            _ => (arg.clone(), None),
        };
        if inline_value.is_some()
            && matches!(
                flag.as_str(),
                "--help"
                    | "-h"
                    | "--version"
                    | "-V"
                    | "--dry-run"
                    | "--yes"
                    | "-y"
                    | "--force"
                    | "--with-dependents"
                    | "--json"
                    | "--tui"
                    | "--wizard"
            )
        {
            return Err(GenError::usage(format!("{flag} does not take a value")));
        }
        match flag.as_str() {
            "--help" | "-h" => cli.help = true,
            "--version" | "-V" => cli.version = true,
            "help" if cli.command.is_none() && cli.positional.is_empty() => cli.help = true,
            "--preset" => {
                let value = take_value(args, &mut index, inline_value, "--preset")?;
                cli.preset = Some(value);
            }
            "--features" | "--feature" | "--modules" => {
                let value = take_value(args, &mut index, inline_value, "--features")?;
                cli.features.extend(split_values(&value));
            }
            "--project" => {
                let value = take_value(args, &mut index, inline_value, "--project")?;
                cli.project = Some(PathBuf::from(value));
            }
            "--source" => {
                let value = take_value(args, &mut index, inline_value, "--source")?;
                cli.source = Some(PathBuf::from(value));
            }
            "--dry-run" => cli.dry_run = true,
            "--yes" | "-y" => cli.yes = true,
            "--force" => cli.force = true,
            "--with-dependents" => cli.with_dependents = true,
            "--json" => cli.json = true,
            "--tui" | "--wizard" => cli.tui = true,
            _ if flag.starts_with('-') => {
                return Err(GenError::usage(format!("unknown flag {flag}\n{USAGE}")));
            }
            _ if cli.command.is_none() => {
                cli.command = Some(arg.clone());
            }
            _ => cli.positional.push(arg.clone()),
        }
        index += 1;
    }
    Ok(cli)
}

fn take_value(
    args: &[String],
    index: &mut usize,
    inline: Option<String>,
    flag: &str,
) -> GenResult<String> {
    if let Some(value) = inline {
        if value.is_empty() {
            return Err(GenError::usage(format!(
                "{flag} requires a non-empty value"
            )));
        }
        return Ok(value);
    }
    *index += 1;
    let value = args
        .get(*index)
        .cloned()
        .ok_or_else(|| GenError::usage(format!("{flag} requires a value")))?;
    if value.is_empty() {
        return Err(GenError::usage(format!(
            "{flag} requires a non-empty value"
        )));
    }
    if value.starts_with("--") {
        return Err(GenError::usage(format!(
            "{flag} requires a value (use {flag}=value for values starting with --)"
        )));
    }
    Ok(value)
}

fn reject_inapplicable(cli: &Cli, allowed: &[&str]) -> GenResult<()> {
    let present: [(&str, bool); 7] = [
        ("preset", cli.preset.is_some()),
        ("features", !cli.features.is_empty()),
        ("source", cli.source.is_some()),
        ("force", cli.force),
        ("with-dependents", cli.with_dependents),
        ("dry-run", cli.dry_run),
        ("yes", cli.yes),
    ];
    for (name, on) in present {
        if on && !allowed.contains(&name) {
            return Err(GenError::usage(format!(
                "--{name} is not applicable to this command"
            )));
        }
    }
    Ok(())
}

fn project_dir(cli: &Cli) -> PathBuf {
    match &cli.project {
        Some(path) => path.clone(),
        None => std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
    }
}

fn load_manifest(
    cli: &Cli,
) -> GenResult<(Manifest, Vec<u8>, std::sync::Arc<dyn crate::source::Source>)> {
    let source = crate::source::resolve_source(cli.source.as_deref())?;
    let bytes = source.manifest_bytes()?;
    let manifest = parse_manifest(&bytes)?;
    Ok((manifest, bytes, source))
}

fn confirm(cli: &Cli, prompt: &str) -> GenResult<()> {
    if cli.dry_run || cli.yes {
        return Ok(());
    }
    if cli.json {
        return Err(GenError::usage(
            "pass --yes in json mode (or use --dry-run)",
        ));
    }
    if !std::io::stdin().is_terminal() {
        return Err(GenError::usage(format!(
            "{prompt}: stdin is not a terminal; pass --yes to apply"
        )));
    }
    eprint!("{prompt} Apply? [y/N] ");
    let mut line = String::new();
    std::io::stdin()
        .lock()
        .read_line(&mut line)
        .map_err(|e| GenError::io(e.to_string()))?;
    let answer = line.trim().to_ascii_lowercase();
    if answer == "y" || answer == "yes" {
        Ok(())
    } else {
        Err(GenError::usage("cancelled"))
    }
}

fn plan_json(plan: &Plan, dry_run: bool, pending: bool) -> GenResult<String> {
    let value = serde_json::json!({
        "action": plan.action,
        "project": plan.project_dir.display().to_string(),
        "preset": plan.meta.preset,
        "added": plan.added_modules,
        "removed": plan.removed_modules,
        "requested": plan.requested_after.iter().collect::<Vec<_>>(),
        "resolved": plan.resolved_after.iter().collect::<Vec<_>>(),
        "tombstones": plan.tombstones_after.iter().collect::<Vec<_>>(),
        "files_written": plan.writes.len(),
        "files_deleted": plan.deletes.len(),
        "warnings": plan.warnings,
        "pending_transaction": pending,
        "dry_run": dry_run,
    });
    Ok(serde_json::to_string_pretty(&value)?)
}

fn print_plan_human(plan: &Plan, applied: bool, recovered: bool, pending: bool) {
    if recovered {
        println!("recovered_interrupted_transaction");
    }
    if pending {
        println!("pending_transaction rollback_on_next_mutating_run");
    }
    println!("action {}", plan.action);
    println!("project {}", plan.project_dir.display());
    if !plan.added_modules.is_empty() {
        println!("added {}", plan.added_modules.join(","));
    }
    if !plan.removed_modules.is_empty() {
        println!("removed {}", plan.removed_modules.join(","));
    }
    println!(
        "resolved {}",
        plan.resolved_after
            .iter()
            .cloned()
            .collect::<Vec<_>>()
            .join(",")
    );
    println!("files_written {}", plan.writes.len());
    println!("files_deleted {}", plan.deletes.len());
    for warning in &plan.warnings {
        println!("warning {warning}");
    }
    if applied {
        if plan.is_noop() {
            println!("no_changes");
        } else {
            println!("next cargo run");
        }
    }
}

fn execute_plan_with_confirmation(
    cli: &Cli,
    plan: Plan,
    recovered: bool,
    confirmed: bool,
) -> GenResult<i32> {
    let pending = if cli.dry_run {
        apply::has_pending_journal(&plan.project_dir)?
    } else {
        false
    };
    if plan.is_noop() {
        if cli.json {
            println!("{}", plan_json(&plan, cli.dry_run, pending)?);
        } else {
            print_plan_human(&plan, true, recovered, pending);
        }
        return Ok(0);
    }
    if cli.dry_run {
        if cli.json {
            println!("{}", plan_json(&plan, true, pending)?);
        } else {
            print_plan_human(&plan, false, recovered, pending);
        }
        return Ok(0);
    }
    let prompt = format!(
        "{} {} (+{} -{} files)",
        plan.action,
        plan.project_dir.display(),
        plan.writes.len(),
        plan.deletes.len()
    );
    if !confirmed {
        confirm(cli, &prompt)?;
    }
    apply::apply_plan(&plan)?;
    if cli.json {
        println!("{}", plan_json(&plan, false, pending)?);
    } else {
        print_plan_human(&plan, true, recovered, pending);
    }
    Ok(0)
}

fn execute_plan(cli: &Cli, plan: Plan, recovered: bool) -> GenResult<i32> {
    execute_plan_with_confirmation(cli, plan, recovered, false)
}

fn recover_project(project: &Path, cli: &Cli) -> GenResult<bool> {
    if cli.dry_run {
        return Ok(false);
    }
    apply::recover(project)
}

fn check_new_target(project: &Path) -> GenResult<()> {
    if project.symlink_metadata().is_ok() {
        if state_path(project).exists() {
            return Err(GenError::usage(format!(
                "{} is already a generated project; use add, remove, or regen",
                project.display()
            )));
        }
        let meta = std::fs::symlink_metadata(project).map_err(|e| GenError::io(e.to_string()))?;
        if meta.is_dir() && !meta.file_type().is_symlink() {
            let mut entries =
                std::fs::read_dir(project).map_err(|e| GenError::io(e.to_string()))?;
            if entries.next().is_some() {
                return Err(GenError::usage(format!(
                    "output directory is not empty: {}",
                    project.display()
                )));
            }
            return Ok(());
        }
        return Err(GenError::usage(format!(
            "output path exists and is not an empty directory: {}",
            project.display()
        )));
    }
    Ok(())
}

fn cmd_new(cli: &Cli) -> GenResult<i32> {
    let name = cli.positional.first().cloned();
    if cli.tui {
        return cmd_wizard(cli);
    }
    reject_inapplicable(
        cli,
        &["preset", "features", "source", "force", "dry-run", "yes"],
    )?;
    if cli.positional.len() > 1 {
        return Err(GenError::usage("new takes exactly one project name"));
    }
    let name = match name {
        Some(value) => value,
        None => {
            return Err(GenError::usage(format!(
                "new requires a project name\n{USAGE}"
            )));
        }
    };
    let preset = cli.preset.clone().unwrap_or_else(|| "standard".to_string());
    let names = crate::paths::derive_names(&name)?;
    let project = match &cli.project {
        Some(path) => path.clone(),
        None => std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(&names.slug),
    };
    if !cli.dry_run {
        apply::recover(&project)?;
    }
    check_new_target(&project)?;
    let (manifest, bytes, source) = load_manifest(cli)?;
    let wizard = Wizard::for_new(
        manifest,
        bytes,
        source,
        &name,
        &preset,
        &cli.features,
        project,
    )?;
    let plan = wizard.plan_new(PlanOptions { force: cli.force })?;
    if !cli.dry_run {
        check_new_target(&plan.project_dir)?;
    }
    execute_plan(cli, plan, false)
}

fn module_ids_from(cli: &Cli) -> Vec<String> {
    let mut out = cli.positional.clone();
    out.extend(cli.features.iter().cloned());
    out
}

fn cmd_add(cli: &Cli) -> GenResult<i32> {
    reject_inapplicable(cli, &["features", "source", "force", "dry-run", "yes"])?;
    let ids = module_ids_from(cli);
    if ids.is_empty() {
        return Err(GenError::usage(format!(
            "add requires at least one module\n{USAGE}"
        )));
    }
    let project = project_dir(cli);
    let recovered = recover_project(&project, cli)?;
    let (manifest, bytes, source) = load_manifest(cli)?;
    let wizard = Wizard::for_existing(manifest, bytes, source, project)?;
    let plan = wizard.plan_add(&ids, PlanOptions { force: cli.force })?;
    execute_plan(cli, plan, recovered)
}

fn cmd_remove(cli: &Cli) -> GenResult<i32> {
    reject_inapplicable(
        cli,
        &[
            "features",
            "source",
            "force",
            "dry-run",
            "yes",
            "with-dependents",
        ],
    )?;
    let ids = module_ids_from(cli);
    if ids.is_empty() {
        return Err(GenError::usage(format!(
            "remove requires at least one module\n{USAGE}"
        )));
    }
    let project = project_dir(cli);
    let recovered = recover_project(&project, cli)?;
    let (manifest, bytes, source) = load_manifest(cli)?;
    let wizard = Wizard::for_existing(manifest, bytes, source, project)?;
    let plan = wizard.plan_remove(&ids, cli.with_dependents, PlanOptions { force: cli.force })?;
    execute_plan(cli, plan, recovered)
}

fn cmd_regen(cli: &Cli) -> GenResult<i32> {
    reject_inapplicable(cli, &["source", "force", "dry-run", "yes"])?;
    if !cli.positional.is_empty() {
        return Err(GenError::usage("regen takes no module arguments"));
    }
    let project = project_dir(cli);
    let recovered = recover_project(&project, cli)?;
    let (manifest, bytes, source) = load_manifest(cli)?;
    let wizard = Wizard::for_existing(manifest, bytes, source, project)?;
    let plan = wizard.plan_regen(PlanOptions { force: cli.force })?;
    execute_plan(cli, plan, recovered)
}

fn cmd_list(cli: &Cli) -> GenResult<i32> {
    reject_inapplicable(cli, &["source"])?;
    if !cli.positional.is_empty() {
        return Err(GenError::usage("list takes no arguments"));
    }
    let (manifest, _bytes, _source) = load_manifest(cli)?;
    let project = project_dir(cli);
    let state = if state_path(&project).exists() {
        Some(ProjectState::load(&project)?)
    } else if cli.project.is_some() {
        return Err(GenError::usage(format!(
            "no generator state in {}",
            project.display()
        )));
    } else {
        None
    };
    let resolved: BTreeSet<String> = state
        .as_ref()
        .map(|s| s.resolved_modules.iter().cloned().collect())
        .unwrap_or_default();
    let requested: BTreeSet<String> = state
        .as_ref()
        .map(|s| s.requested_modules.iter().cloned().collect())
        .unwrap_or_default();
    if cli.json {
        let modules: Vec<serde_json::Value> = manifest
            .sorted_modules()
            .iter()
            .map(|module| {
                serde_json::json!({
                    "id": module.id,
                    "label": module.label,
                    "tier": module.tier.as_str(),
                    "feature": module.feature,
                    "experimental": module.experimental,
                    "selected": resolved.contains(&module.id),
                    "requested": requested.contains(&module.id),
                    "requires": module.requires,
                    "conflicts": module.conflicts,
                })
            })
            .collect();
        let value = serde_json::json!({
            "project": if state.is_some() { Some(project.display().to_string()) } else { None },
            "preset": state.as_ref().map(|s| s.preset.clone()),
            "modules": modules,
        });
        println!("{}", serde_json::to_string_pretty(&value)?);
        return Ok(0);
    }
    for module in manifest.sorted_modules() {
        let mark = if resolved.contains(&module.id) {
            "selected"
        } else {
            "available"
        };
        let req = if requested.contains(&module.id) {
            " requested"
        } else {
            ""
        };
        let exp = if module.experimental || module.tier == Tier::Experimental {
            " experimental"
        } else {
            ""
        };
        println!(
            "{}\t{}\t{}\t{}{}{}",
            module.id,
            module.tier.as_str(),
            mark,
            req,
            exp,
            module.label
        );
    }
    Ok(0)
}

fn cmd_status(cli: &Cli) -> GenResult<i32> {
    reject_inapplicable(cli, &[])?;
    if !cli.positional.is_empty() {
        return Err(GenError::usage("status takes no arguments"));
    }
    let project = project_dir(cli);
    let state = ProjectState::load(&project)?;
    let mismatches = state.find_mismatches(&project);
    let pending = apply::has_pending_journal(&project)?;
    if cli.json {
        let value = serde_json::json!({
            "project": project.display().to_string(),
            "name": state.name,
            "slug": state.slug,
            "crate_name": state.crate_name,
            "app_id": state.app_id,
            "preset": state.preset,
            "requested": state.requested_modules,
            "resolved": state.resolved_modules,
            "tombstones": state.migration_tombstones,
            "modified": mismatches,
            "pending_transaction": pending,
        });
        println!("{}", serde_json::to_string_pretty(&value)?);
        return Ok(0);
    }
    println!("project {}", project.display());
    println!("name {}", state.name);
    println!("slug {}", state.slug);
    println!("crate {}", state.crate_name);
    println!("app_id {}", state.app_id);
    println!("preset {}", state.preset);
    println!("requested {}", state.requested_modules.join(","));
    println!("resolved {}", state.resolved_modules.join(","));
    if !state.migration_tombstones.is_empty() {
        println!("tombstones {}", state.migration_tombstones.join(","));
    }
    if pending {
        println!("pending_transaction rollback_on_next_mutating_run");
    }
    if mismatches.is_empty() {
        println!("modified none");
    } else {
        for mismatch in &mismatches {
            println!("modified {mismatch}");
        }
    }
    Ok(0)
}

fn cmd_wizard(cli: &Cli) -> GenResult<i32> {
    #[cfg(feature = "tui")]
    {
        reject_inapplicable(
            cli,
            &["preset", "features", "source", "force", "dry-run", "yes"],
        )?;
        if cli.positional.len() > 1 {
            return Err(GenError::usage("wizard takes at most one project name"));
        }
        if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
            return Err(GenError::usage("wizard requires a terminal"));
        }
        let project = project_dir(cli);
        let preset = cli.preset.clone().unwrap_or_else(|| "standard".to_string());
        let mut recovered = false;
        let journal_target = apply::has_pending_journal(&project)?;
        if !cli.dry_run && (state_path(&project).exists() || journal_target) {
            recovered = apply::recover(&project)?;
        }
        let existing = state_path(&project).exists();
        let (manifest, bytes, source) = load_manifest(cli)?;
        let mut new_name: Option<String> = None;
        let wizard = if existing {
            let mut wizard = Wizard::for_existing(manifest, bytes, source, project.clone())?;
            if !cli.features.is_empty() {
                wizard.add_initial_requested(&cli.features)?;
            }
            let dropped: Vec<String> = wizard
                .initial_requested
                .iter()
                .filter(|id| !wizard.manifest.modules.contains_key(id.as_str()))
                .cloned()
                .collect();
            if !dropped.is_empty() {
                eprintln!(
                    "warning: dropping unknown module(s) from stored selection: {}",
                    dropped.join(", ")
                );
            }
            wizard
        } else {
            let name = cli.positional.first().cloned().unwrap_or_else(|| {
                project
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "my-app".to_string())
            });
            let target = if cli.project.is_some() || journal_target {
                project
            } else {
                std::env::current_dir()
                    .unwrap_or_else(|_| PathBuf::from("."))
                    .join(crate::paths::slugify(&name)?)
            };
            if !cli.dry_run {
                recovered |= apply::recover(&target)?;
            }
            check_new_target(&target)?;
            new_name = Some(name.clone());
            let wizard = Wizard::for_new(
                manifest,
                bytes,
                source,
                &name,
                &preset,
                &cli.features,
                target,
            )?;
            crate::resolve::resolve(&wizard.manifest, &wizard.initial_requested)?;
            wizard
        };
        let effective_project = wizard.project_dir.clone();
        let outcome = crate::tui::run(wizard)?;
        match outcome {
            crate::tui::Outcome::Quit => {
                if cli.json {
                    println!(
                        "{}",
                        serde_json::json!({"action": "wizard", "applied": false, "quit": true})
                    );
                } else {
                    println!("cancelled");
                }
                Ok(0)
            }
            crate::tui::Outcome::Apply(desired) => {
                let (manifest2, bytes2, source2) = load_manifest(cli)?;
                let wizard2 = if existing || state_path(&effective_project).exists() {
                    Wizard::for_existing(manifest2, bytes2, source2, effective_project.clone())?
                } else {
                    check_new_target(&effective_project)?;
                    let name = new_name.unwrap_or_else(|| {
                        effective_project
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| "my-app".to_string())
                    });
                    Wizard::for_new_with_requested(
                        manifest2,
                        bytes2,
                        source2,
                        &name,
                        &preset,
                        desired.clone(),
                        effective_project.clone(),
                    )?
                };
                let plan = wizard2.plan_desired(&desired, PlanOptions { force: cli.force })?;
                execute_plan_with_confirmation(cli, plan, recovered, true)
            }
        }
    }
    #[cfg(not(feature = "tui"))]
    {
        let _ = cli;
        Err(GenError::usage(
            "wizard requires the tui feature; rebuild with --features tui",
        ))
    }
}

pub fn run() -> i32 {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    match run_inner(&args) {
        Ok(code) => code,
        Err(err) => {
            eprintln!("error: {}", err.message);
            err.code
        }
    }
}

fn run_inner(args: &[String]) -> GenResult<i32> {
    if args.is_empty() {
        #[cfg(feature = "tui")]
        {
            if std::io::stdin().is_terminal() {
                return cmd_wizard(&Cli::default());
            }
        }
        println!("{USAGE}");
        return Ok(2);
    }
    let cli = parse_args(args)?;
    if cli.help {
        println!("{USAGE}");
        return Ok(0);
    }
    if cli.version {
        println!("create-gpui-starter {}", env!("CARGO_PKG_VERSION"));
        return Ok(0);
    }
    if cli.tui {
        return cmd_wizard(&cli);
    }
    match cli.command.as_deref() {
        Some("new") => cmd_new(&cli),
        Some("add") => cmd_add(&cli),
        Some("remove") => cmd_remove(&cli),
        Some("regen") => cmd_regen(&cli),
        Some("list") => cmd_list(&cli),
        Some("status") => cmd_status(&cli),
        Some("wizard") | Some("tui") => cmd_wizard(&cli),
        Some(other) => Err(GenError::usage(format!("unknown command {other}\n{USAGE}"))),
        None => {
            println!("{USAGE}");
            Ok(2)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn boolean_flags_reject_inline_values() {
        for flag in [
            "--dry-run=false",
            "--force=false",
            "--yes=false",
            "--json=false",
        ] {
            let error = parse_args(&args(&["add", "music", flag])).unwrap_err();
            assert!(
                error.message.contains("does not take a value"),
                "{flag}: {error:?}"
            );
        }
    }

    #[test]
    fn separate_value_must_not_look_like_a_flag() {
        let error = parse_args(&args(&["list", "--project", "--json"])).unwrap_err();
        assert!(error.message.contains("requires a value"), "{error:?}");
        let cli = parse_args(&args(&["list", "--project=--json"])).unwrap();
        assert_eq!(cli.project, Some(PathBuf::from("--json")));
    }

    #[test]
    fn help_as_project_name_is_a_positional_not_usage() {
        let cli = parse_args(&args(&["new", "help"])).unwrap();
        assert!(!cli.help);
        assert_eq!(cli.positional, vec!["help".to_string()]);
        let cli = parse_args(&args(&["help"])).unwrap();
        assert!(cli.help);
    }

    #[test]
    fn version_flag_is_accepted_without_a_command() {
        for flag in ["--version", "-V"] {
            assert!(parse_args(&args(&[flag])).unwrap().version);
        }
        assert!(parse_args(&args(&["--version=1"])).is_err());
    }

    #[test]
    fn inapplicable_flags_are_rejected_per_command() {
        let mut cli = parse_args(&args(&["status", "--source", "."])).unwrap();
        assert!(reject_inapplicable(&cli, &[]).is_err());
        cli = parse_args(&args(&["add", "music", "--preset", "full"])).unwrap();
        assert!(
            reject_inapplicable(&cli, &["features", "source", "force", "dry-run", "yes"]).is_err()
        );
        cli = parse_args(&args(&["new", "app", "--preset", "minimal"])).unwrap();
        assert!(
            reject_inapplicable(
                &cli,
                &["preset", "features", "source", "force", "dry-run", "yes"]
            )
            .is_ok()
        );
    }
}
