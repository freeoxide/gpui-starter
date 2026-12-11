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
}

const USAGE: &str = "usage: create-gpui-starter <new|add|remove|list|status|regen|wizard> [options]\n  new <name> [--preset minimal|standard|full] [--features a,b] [--project DIR] [--source DIR] [--dry-run] [--yes] [--force] [--json]\n  add <module>... [--project DIR] [--source DIR] [--dry-run] [--yes] [--force] [--json]\n  remove <module>... [--project DIR] [--with-dependents] [--dry-run] [--yes] [--force] [--json]\n  list [--project DIR] [--source DIR] [--json]\n  status [--project DIR] [--json]\n  regen [--project DIR] [--source DIR] [--dry-run] [--yes] [--force] [--json]\n  wizard [name] [--preset minimal|standard|full] [--project DIR] [--source DIR] [--dry-run] [--force] (requires the tui feature)";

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
        match flag.as_str() {
            "--help" | "-h" | "help" => cli.help = true,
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
        return Ok(value);
    }
    *index += 1;
    args.get(*index)
        .cloned()
        .ok_or_else(|| GenError::usage(format!("{flag} requires a value")))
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

fn plan_json(plan: &Plan, applied: bool) -> GenResult<String> {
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
        "dry_run": !applied,
    });
    Ok(serde_json::to_string_pretty(&value)?)
}

fn print_plan_human(plan: &Plan, applied: bool, recovered: bool) {
    if recovered {
        println!("recovered_interrupted_transaction");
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
            for module in &plan.added_modules {
                let _ = module;
            }
        }
    }
}

fn execute_plan(cli: &Cli, plan: Plan, recovered: bool) -> GenResult<i32> {
    if plan.is_noop() {
        if cli.json {
            println!("{}", plan_json(&plan, false)?);
        } else {
            print_plan_human(&plan, true, recovered);
        }
        return Ok(0);
    }
    if cli.dry_run {
        if cli.json {
            println!("{}", plan_json(&plan, false)?);
        } else {
            print_plan_human(&plan, false, recovered);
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
    confirm(cli, &prompt)?;
    apply::apply_plan(&plan)?;
    if cli.json {
        println!("{}", plan_json(&plan, true)?);
    } else {
        print_plan_human(&plan, true, recovered);
    }
    Ok(0)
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
    let name = match name {
        Some(value) => value,
        None => {
            if true {
                return cmd_wizard(cli);
            }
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
    let plan = wizard.plan_new(&cli.features, PlanOptions { force: cli.force })?;
    if !cli.dry_run {
        check_new_target(&plan.project_dir)?;
    }
    execute_plan(cli, plan, false)
}

fn module_ids_from(cli: &Cli, command: &str) -> Vec<String> {
    let mut out = cli.positional.clone();
    out.extend(cli.features.iter().cloned());
    let _ = command;
    out
}

fn cmd_add(cli: &Cli) -> GenResult<i32> {
    let ids = module_ids_from(cli, "add");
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
    let ids = module_ids_from(cli, "remove");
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
    let project = project_dir(cli);
    let state = ProjectState::load(&project)?;
    let mismatches = state.find_mismatches(&project);
    let pending = apply::has_pending_journal(&project);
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
        let project = project_dir(cli);
        let (manifest, bytes, source) = load_manifest(cli)?;
        let preset = cli.preset.clone().unwrap_or_else(|| "standard".to_string());
        let wizard = if state_path(&project).exists() {
            Wizard::for_existing(manifest, bytes, source, project.clone())?
        } else {
            let name = cli.positional.first().cloned().unwrap_or_else(|| {
                project
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "my-app".to_string())
            });
            let target = if cli.project.is_some() {
                project
            } else {
                std::env::current_dir()
                    .unwrap_or_else(|_| PathBuf::from("."))
                    .join(crate::paths::slugify(&name)?)
            };
            check_new_target(&target)?;
            Wizard::for_new(
                manifest,
                bytes,
                source,
                &name,
                &preset,
                &cli.features,
                target,
            )?
        };
        let is_new = wizard.current.is_none();
        let effective_project = wizard.project_dir.clone();
        if !cli.dry_run {
            let _ = apply::recover(&effective_project);
        }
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
                let _ = is_new;
                let project2 = effective_project.clone();
                let (manifest2, bytes2, source2) = load_manifest(cli)?;
                let wizard2 = if state_path(&project2).exists() || !is_new {
                    Wizard::for_existing(manifest2, bytes2, source2, project2)?
                } else {
                    let preset2 = cli.preset.clone().unwrap_or_else(|| "standard".to_string());
                    let name2 = cli
                        .positional
                        .first()
                        .cloned()
                        .unwrap_or_else(|| "my-app".to_string());
                    Wizard::for_new(manifest2, bytes2, source2, &name2, &preset2, &[], project2)?
                };
                let plan = wizard2.plan_desired(&desired, PlanOptions { force: cli.force })?;
                execute_plan(cli, plan, false)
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
