use std::collections::BTreeSet;
use std::io;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_platform_tui::{
    App, AppOptions, AppView, Input, Modifiers, MouseButton, MouseInput, MouseKind, Root, RunEvent,
    run_app,
};
use ratatui_core::terminal::Terminal;
use ratatui_crossterm::CrosstermBackend;
use ratatui_crossterm::crossterm::event::{
    self, Event, KeyCode, KeyEventKind, KeyModifiers, MouseButton as CtMouseButton, MouseEventKind,
};
use ratatui_crossterm::crossterm::{execute, terminal};

use crate::error::{GenError, GenResult};
use crate::plan::Wizard;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Apply(BTreeSet<String>),
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Apply,
    Quit,
}

struct Row {
    id: String,
    label: String,
    tier: String,
    locked: bool,
    experimental: bool,
}

struct Shared {
    title: String,
    rows: Vec<Row>,
    desired: BTreeSet<String>,
    cursor: usize,
    action: Option<Action>,
}

static SHARED: OnceLock<Arc<Mutex<Shared>>> = OnceLock::new();

fn render_lines(shared: &Shared) -> String {
    let mut lines: Vec<String> = Vec::new();
    lines.push(shared.title.clone());
    lines.push("up/down move, space toggle, enter apply, q quit".to_string());
    lines.push(String::new());
    for (index, row) in shared.rows.iter().enumerate() {
        let cursor = if index == shared.cursor { ">" } else { " " };
        let mark = if shared.desired.contains(&row.id) {
            "[x]"
        } else {
            "[ ]"
        };
        let lock = if row.locked { " locked" } else { "" };
        let exp = if row.experimental && row.tier != "experimental" {
            " experimental"
        } else {
            ""
        };
        lines.push(format!(
            "{cursor} {mark} {} {} ({}{}{})",
            row.id, row.label, row.tier, lock, exp
        ));
    }
    lines.push(String::new());
    lines.push("enter rows are resolved through requires closure when applied".to_string());
    lines.join("\n")
}

#[component]
fn WizardPage() -> impl IntoElement {
    let shared = SHARED.get().expect("wizard shared state").clone();
    let tick = signal(0u32);
    let down_shared = shared.clone();
    on_key("Down", move |_| {
        if let Ok(mut guard) = down_shared.lock()
            && !guard.rows.is_empty()
        {
            guard.cursor = (guard.cursor + 1) % guard.rows.len();
        }
        tick.update(|value| *value += 1);
    });
    let up_shared = shared.clone();
    on_key("Up", move |_| {
        if let Ok(mut guard) = up_shared.lock()
            && !guard.rows.is_empty()
        {
            guard.cursor = if guard.cursor == 0 {
                guard.rows.len() - 1
            } else {
                guard.cursor - 1
            };
        }
        tick.update(|value| *value += 1);
    });
    let toggle_shared = shared.clone();
    on_key("space", move |_| {
        if let Ok(mut guard) = toggle_shared.lock()
            && let Some(row) = guard.rows.get(guard.cursor).map(|row| row.id.clone())
        {
            let locked = guard.rows[guard.cursor].locked;
            if !locked {
                if guard.desired.contains(&row) {
                    guard.desired.remove(&row);
                } else {
                    guard.desired.insert(row);
                }
            }
        }
        tick.update(|value| *value += 1);
    });
    let enter_shared = shared.clone();
    on_key("Enter", move |_| {
        if let Ok(mut guard) = enter_shared.lock() {
            guard.action = Some(Action::Apply);
        }
        tick.update(|value| *value += 1);
    });
    let quit_shared = shared.clone();
    on_key("q", move |_| {
        if let Ok(mut guard) = quit_shared.lock() {
            guard.action = Some(Action::Quit);
        }
        tick.update(|value| *value += 1);
    });
    let esc_shared = shared.clone();
    on_key("Escape", move |_| {
        if let Ok(mut guard) = esc_shared.lock() {
            guard.action = Some(Action::Quit);
        }
        tick.update(|value| *value += 1);
    });
    let ctrl_shared = shared.clone();
    on_key("ctrl+c", move |_| {
        if let Ok(mut guard) = ctrl_shared.lock() {
            guard.action = Some(Action::Quit);
        }
        tick.update(|value| *value += 1);
    });
    let text_shared = shared.clone();
    view().flex_1().child(text(move || {
        let _ = tick.get();
        let guard = text_shared.lock().expect("wizard lock");
        render_lines(&guard)
    }))
}

fn restore_terminal() {
    let mut stdout = io::stdout();
    let _ = execute!(
        stdout,
        terminal::LeaveAlternateScreen,
        event::DisableMouseCapture
    );
    let _ = terminal::disable_raw_mode();
}

fn map_modifiers(modifiers: KeyModifiers) -> Modifiers {
    Modifiers {
        ctrl: modifiers.contains(KeyModifiers::CONTROL),
        alt: modifiers.contains(KeyModifiers::ALT),
        shift: modifiers.contains(KeyModifiers::SHIFT),
        cmd: modifiers.contains(KeyModifiers::SUPER) || modifiers.contains(KeyModifiers::META),
        alt_graph: false,
    }
}

fn map_key(code: KeyCode) -> Option<(String, bool)> {
    match code {
        KeyCode::Char(ch) => Some((ch.to_string(), ch.is_ascii_uppercase())),
        KeyCode::Enter => Some(("Enter".to_string(), false)),
        KeyCode::Esc => Some(("Escape".to_string(), false)),
        KeyCode::Backspace => Some(("Backspace".to_string(), false)),
        KeyCode::Tab => Some(("Tab".to_string(), false)),
        KeyCode::BackTab => Some(("Tab".to_string(), true)),
        KeyCode::Up => Some(("Up".to_string(), false)),
        KeyCode::Down => Some(("Down".to_string(), false)),
        KeyCode::Left => Some(("Left".to_string(), false)),
        KeyCode::Right => Some(("Right".to_string(), false)),
        KeyCode::Home => Some(("Home".to_string(), false)),
        KeyCode::End => Some(("End".to_string(), false)),
        KeyCode::PageUp => Some(("PageUp".to_string(), false)),
        KeyCode::PageDown => Some(("PageDown".to_string(), false)),
        KeyCode::Delete => Some(("Delete".to_string(), false)),
        KeyCode::Insert => Some(("Insert".to_string(), false)),
        KeyCode::F(n) => Some((format!("F{n}"), false)),
        KeyCode::Null => Some(("Null".to_string(), false)),
        KeyCode::CapsLock => Some(("CapsLock".to_string(), false)),
        KeyCode::ScrollLock => Some(("ScrollLock".to_string(), false)),
        KeyCode::NumLock => Some(("NumLock".to_string(), false)),
        KeyCode::PrintScreen => Some(("PrintScreen".to_string(), false)),
        KeyCode::Pause => Some(("Pause".to_string(), false)),
        KeyCode::Menu => Some(("Menu".to_string(), false)),
        _ => None,
    }
}

fn map_button(button: CtMouseButton) -> MouseButton {
    match button {
        CtMouseButton::Left => MouseButton::Left,
        CtMouseButton::Right => MouseButton::Right,
        CtMouseButton::Middle => MouseButton::Middle,
    }
}

fn shared_action(shared: &Arc<Mutex<Shared>>) -> Option<Action> {
    shared.lock().ok().and_then(|guard| guard.action)
}

pub fn run(wizard: Wizard) -> GenResult<Outcome> {
    let initial = wizard.initial_resolved();
    let requested_for_new = if wizard.current.is_none() {
        match crate::resolve::resolve(
            &wizard.manifest,
            &crate::resolve::preset_requested(&wizard.manifest, &wizard.meta.preset)
                .unwrap_or_default(),
        ) {
            Ok(resolution) => resolution.requested,
            Err(_) => wizard.manifest.core_ids(),
        }
    } else {
        initial.clone()
    };
    let mut desired: BTreeSet<String> = if wizard.current.is_none() {
        requested_for_new
    } else {
        initial.clone()
    };
    for core in wizard.manifest.core_ids() {
        desired.insert(core);
    }
    let title = if wizard.current.is_some() {
        format!(
            "create-gpui-starter: add/remove modules in {}",
            wizard.project_dir.display()
        )
    } else {
        format!(
            "create-gpui-starter: new project {} (preset {})",
            wizard.meta.name, wizard.meta.preset
        )
    };
    let rows: Vec<Row> = wizard
        .manifest
        .sorted_modules()
        .iter()
        .map(|module| Row {
            id: module.id.clone(),
            label: module.label.clone(),
            tier: module.tier.as_str().to_string(),
            locked: module.tier == crate::manifest::Tier::Core,
            experimental: module.experimental || module.tier == crate::manifest::Tier::Experimental,
        })
        .collect();
    let shared = Arc::new(Mutex::new(Shared {
        title,
        rows,
        desired,
        cursor: 0,
        action: None,
    }));
    SHARED
        .set(shared.clone())
        .map_err(|_| GenError::usage("wizard already running"))?;
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore_terminal();
        original_hook(info);
    }));
    let result = run_inner(shared.clone());
    restore_terminal();
    let _ = std::panic::take_hook();
    std::panic::set_hook(Box::new(|info| {
        eprintln!("panicked: {info}");
    }));
    result
}

fn run_inner(shared: Arc<Mutex<Shared>>) -> GenResult<Outcome> {
    terminal::enable_raw_mode().map_err(|e| GenError::io(format!("enable raw mode: {e}")))?;
    let mut stdout = io::stdout();
    execute!(
        stdout,
        terminal::EnterAlternateScreen,
        event::EnableMouseCapture,
        event::EnableFocusChange,
        event::EnableBracketedPaste
    )
    .map_err(|e| GenError::io(format!("enter alternate screen: {e}")))?;
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal =
        Terminal::new(backend).map_err(|e| GenError::io(format!("create terminal: {e}")))?;
    terminal
        .clear()
        .map_err(|e| GenError::io(format!("clear terminal: {e}")))?;
    let mut options = AppOptions::default();
    options.ui_sets = vec![nsh_base::registry()];
    options.cache = nsh_platform_tui::CacheOptions::off();
    let mut view = AppView::new(options);
    view.load(App::Rust(Root::new::<WizardPage>(|| ())))
        .map_err(|e| GenError::io(format!("load wizard surface: {e}")))?;
    let poll_shared = shared.clone();
    let result = run_app(
        &mut terminal,
        &mut view,
        move |wait: Duration| -> Result<RunEvent, io::Error> {
            if shared_action(&poll_shared).is_some() {
                return Ok(RunEvent::Exit);
            }
            if !event::poll(wait)? {
                return Ok(RunEvent::Idle);
            }
            match event::read()? {
                Event::Key(key) => {
                    if key.kind == KeyEventKind::Release {
                        return Ok(RunEvent::Idle);
                    }
                    let Some((name, upper_shift)) = map_key(key.code) else {
                        return Ok(RunEvent::Idle);
                    };
                    let mut modifiers = map_modifiers(key.modifiers);
                    if upper_shift {
                        modifiers.shift = true;
                    }
                    Ok(RunEvent::Input(Input::Key {
                        key: name,
                        modifiers,
                        release: false,
                    }))
                }
                Event::Mouse(mouse) => {
                    let kind = match mouse.kind {
                        MouseEventKind::Down(button) => MouseKind::Down(map_button(button)),
                        MouseEventKind::Up(button) => MouseKind::Up(map_button(button)),
                        MouseEventKind::Drag(_) => MouseKind::Move,
                        MouseEventKind::Moved => MouseKind::Move,
                        MouseEventKind::ScrollDown => MouseKind::Wheel { x: 0, y: 3 },
                        MouseEventKind::ScrollUp => MouseKind::Wheel { x: 0, y: -3 },
                        MouseEventKind::ScrollLeft => MouseKind::Wheel { x: -3, y: 0 },
                        MouseEventKind::ScrollRight => MouseKind::Wheel { x: 3, y: 0 },
                    };
                    let mut mouse_input = MouseInput::default();
                    mouse_input.kind = kind;
                    mouse_input.column = mouse.column;
                    mouse_input.row = mouse.row;
                    mouse_input.modifiers = map_modifiers(mouse.modifiers);
                    Ok(RunEvent::Input(Input::Mouse(mouse_input)))
                }
                Event::Resize(_, _) => Ok(RunEvent::Redraw),
                Event::Paste(text) => Ok(RunEvent::Input(Input::Paste(text))),
                Event::FocusGained => Ok(RunEvent::Input(Input::Focus(true))),
                Event::FocusLost => Ok(RunEvent::Input(Input::Focus(false))),
            }
        },
    );
    if let Err(error) = result {
        return Err(GenError::io(format!("wizard terminal loop: {error}")));
    }
    let guard = shared
        .lock()
        .map_err(|_| GenError::io("wizard state lock poisoned"))?;
    match guard.action {
        Some(Action::Apply) => Ok(Outcome::Apply(guard.desired.clone())),
        _ => Ok(Outcome::Quit),
    }
}
