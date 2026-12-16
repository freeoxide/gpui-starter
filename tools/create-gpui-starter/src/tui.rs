use std::collections::BTreeSet;
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_platform_tui::{App, AppOptions, AppView, Input, Modifiers, Root, RunEvent, run_app};
use ratatui_core::terminal::Terminal;
use ratatui_crossterm::CrosstermBackend;
use ratatui_crossterm::crossterm::event::{
    self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers,
};
use ratatui_crossterm::crossterm::{execute, terminal};

use crate::error::{GenError, GenResult};
use crate::manifest::Manifest;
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
    manifest: Manifest,
    rows: Vec<Row>,
    desired: BTreeSet<String>,
    applied: Option<BTreeSet<String>>,
    cursor: usize,
    viewport_rows: usize,
    focused: bool,
    refresh_pending: bool,
    action: Option<Action>,
}

static SHARED: Mutex<Option<Arc<Mutex<Shared>>>> = Mutex::new(None);

struct SharedGuard;

impl Drop for SharedGuard {
    fn drop(&mut self) {
        *lock_mutex(&SHARED) = None;
    }
}

fn lock_mutex<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn install_shared(shared: Arc<Mutex<Shared>>) -> GenResult<()> {
    let mut slot = lock_mutex(&SHARED);
    if slot.is_some() {
        return Err(GenError::usage("wizard already running"));
    }
    *slot = Some(shared);
    Ok(())
}

fn current_shared() -> Option<Arc<Mutex<Shared>>> {
    lock_mutex(&SHARED).as_ref().cloned()
}

fn update_shared(shared: &Arc<Mutex<Shared>>, update: impl FnOnce(&mut Shared)) {
    update(&mut lock_mutex(shared));
}

fn request_action(guard: &mut Shared, action: Action) {
    if guard.action.is_none() {
        guard.action = Some(action);
    }
}

fn render_lines(shared: &Shared) -> String {
    let (resolved, error) = match crate::resolve::resolve(&shared.manifest, &shared.desired) {
        Ok(resolution) => (resolution.resolved, None),
        Err(error) => (BTreeSet::new(), Some(error.to_string())),
    };
    let height = shared.viewport_rows.max(1);
    let compact = height < 10;
    if height == 1 {
        return shared.title.clone();
    }
    let visible = if height < 3 {
        0
    } else if compact {
        height.saturating_sub(if error.is_some() { 3 } else { 2 })
    } else {
        height.saturating_sub(8).max(1)
    };
    let mut lines: Vec<String> = Vec::new();
    lines.push(shared.title.clone());
    if !compact {
        lines.push("up/down move, space toggle, enter apply, q/esc quit".to_string());
        match &error {
            Some(error) => lines.push(format!("error: {error}")),
            None => lines.push(String::new()),
        }
        lines.push(String::new());
    } else if height >= 3
        && let Some(error) = &error
    {
        lines.push(format!("error: {error}"));
    }
    let total = shared.rows.len();
    let cursor = shared.cursor.min(total.saturating_sub(1));
    let start = if total <= visible {
        0
    } else {
        let centered = cursor.saturating_sub(visible / 2);
        centered.min(total - visible)
    };
    let end = (start + visible).min(total);
    if start > 0 && !compact {
        lines.push(format!("... {start} more above"));
    }
    for (offset, row) in shared.rows[start..end].iter().enumerate() {
        let index = start + offset;
        let cursor_mark = if index == cursor { ">" } else { " " };
        let requested = shared.desired.contains(&row.id);
        let auto = !requested && resolved.contains(&row.id);
        let mark = if requested {
            "[x]"
        } else if auto {
            "[+]"
        } else {
            "[ ]"
        };
        let lock = if row.locked { " locked" } else { "" };
        let exp = if row.experimental && row.tier != "experimental" {
            " experimental"
        } else {
            ""
        };
        let auto_tag = if auto { " auto" } else { "" };
        lines.push(format!(
            "{cursor_mark} {mark} {} {} ({}{}{}{})",
            row.id, row.label, row.tier, lock, exp, auto_tag
        ));
    }
    if end < total && !compact {
        lines.push(format!("... {} more below", total - end));
    }
    if !compact {
        lines.push(String::new());
    }
    if error.is_some() {
        lines.push("resolve the error before applying".to_string());
    } else {
        lines.push(format!(
            "requested {} resolved {} modules",
            shared.desired.len(),
            resolved.len()
        ));
    }
    lines.join("\n")
}

#[component]
fn WizardPage() -> impl IntoElement {
    let shared = current_shared();
    let tick = signal(0u32);
    let down_shared = shared.clone();
    on_key("Down", move |_| {
        if let Some(shared) = &down_shared {
            update_shared(shared, move_cursor_down);
        }
        tick.update(|value| *value += 1);
    });
    let up_shared = shared.clone();
    on_key("Up", move |_| {
        if let Some(shared) = &up_shared {
            update_shared(shared, move_cursor_up);
        }
        tick.update(|value| *value += 1);
    });
    let toggle_shared = shared.clone();
    on_key("space", move |_| {
        if let Some(shared) = &toggle_shared {
            update_shared(shared, |guard| {
                if guard.action.is_some() {
                    return;
                }
                let selected = guard
                    .rows
                    .get(guard.cursor)
                    .map(|row| (row.id.clone(), row.locked));
                if let Some((id, false)) = selected
                    && !guard.desired.remove(&id)
                {
                    guard.desired.insert(id);
                }
            });
        }
        tick.update(|value| *value += 1);
    });
    let enter_shared = shared.clone();
    on_key("Enter", move |_| {
        if let Some(shared) = &enter_shared {
            update_shared(shared, |guard| {
                if crate::resolve::resolve(&guard.manifest, &guard.desired).is_ok() {
                    guard.applied = Some(guard.desired.clone());
                    request_action(guard, Action::Apply);
                }
            });
        }
        tick.update(|value| *value += 1);
    });
    let quit_shared = shared.clone();
    on_key("q", move |_| {
        if let Some(shared) = &quit_shared {
            update_shared(shared, |guard| {
                request_action(guard, Action::Quit);
            });
        }
        tick.update(|value| *value += 1);
    });
    let upper_quit_shared = shared.clone();
    on_key("shift+q", move |_| {
        if let Some(shared) = &upper_quit_shared {
            update_shared(shared, |guard| {
                request_action(guard, Action::Quit);
            });
        }
        tick.update(|value| *value += 1);
    });
    let esc_shared = shared.clone();
    on_key("Escape", move |_| {
        if let Some(shared) = &esc_shared {
            update_shared(shared, |guard| {
                request_action(guard, Action::Quit);
            });
        }
        tick.update(|value| *value += 1);
    });
    let ctrl_shared = shared.clone();
    on_key("ctrl+c", move |_| {
        if let Some(shared) = &ctrl_shared {
            update_shared(shared, |guard| {
                request_action(guard, Action::Quit);
            });
        }
        tick.update(|value| *value += 1);
    });
    on_key("F2", move |_| {
        tick.update(|value| *value += 1);
    });
    let text_shared = shared;
    view().flex_1().child(text(move || {
        let _ = tick.get();
        let Some(shared) = &text_shared else {
            return "wizard state unavailable".to_string();
        };
        render_lines(&lock_mutex(shared))
    }))
}

fn restore_terminal() -> io::Result<()> {
    let mut stdout = io::stdout();
    let modes = execute!(
        stdout,
        terminal::LeaveAlternateScreen,
        event::DisableMouseCapture,
        event::DisableFocusChange,
        event::DisableBracketedPaste,
        ratatui_crossterm::crossterm::cursor::Show
    );
    let raw = terminal::disable_raw_mode();
    modes.and(raw)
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

fn handled_key(key: &KeyEvent) -> bool {
    if key.kind != KeyEventKind::Press {
        return false;
    }
    match key.code {
        KeyCode::Up | KeyCode::Down | KeyCode::Enter | KeyCode::Esc | KeyCode::F(2) => {
            key.modifiers.is_empty()
        }
        KeyCode::Char(' ') => key.modifiers.is_empty(),
        KeyCode::Char('q') => key.modifiers.is_empty() || key.modifiers == KeyModifiers::SHIFT,
        KeyCode::Char('Q') => key.modifiers == KeyModifiers::SHIFT,
        KeyCode::Char('c') => key.modifiers == KeyModifiers::CONTROL,
        _ => false,
    }
}

fn map_key(code: KeyCode) -> Option<(String, bool)> {
    match code {
        KeyCode::Char(ch) => Some((ch.to_string(), ch.is_ascii_uppercase())),
        KeyCode::Enter => Some(("Enter".to_string(), false)),
        KeyCode::Esc => Some(("Escape".to_string(), false)),
        KeyCode::Up => Some(("Up".to_string(), false)),
        KeyCode::Down => Some(("Down".to_string(), false)),
        KeyCode::F(2) => Some(("F2".to_string(), false)),
        _ => None,
    }
}

fn shared_action(shared: &Arc<Mutex<Shared>>) -> Option<Action> {
    lock_mutex(shared).action
}

fn move_cursor_down(guard: &mut Shared) {
    if !guard.rows.is_empty() {
        guard.cursor = (guard.cursor + 1) % guard.rows.len();
    }
}

fn move_cursor_up(guard: &mut Shared) {
    if !guard.rows.is_empty() {
        guard.cursor = if guard.cursor == 0 {
            guard.rows.len() - 1
        } else {
            guard.cursor - 1
        };
    }
}

fn take_refresh(shared: &Arc<Mutex<Shared>>) -> bool {
    let mut guard = lock_mutex(shared);
    if guard.refresh_pending && guard.focused {
        guard.refresh_pending = false;
        true
    } else {
        false
    }
}

fn set_viewport(shared: &Arc<Mutex<Shared>>, height: u16) {
    update_shared(shared, |guard| {
        guard.viewport_rows = usize::from(height.max(1));
    });
}

#[cfg(unix)]
struct SignalWatch {
    ids: Vec<signal_hook::SigId>,
    pending: Arc<std::sync::atomic::AtomicI32>,
}

#[cfg(unix)]
#[derive(Clone)]
struct SignalFlags {
    pending: Arc<std::sync::atomic::AtomicI32>,
}

#[cfg(unix)]
fn record_signal(pending: &std::sync::atomic::AtomicI32, signal: i32) {
    let _ = pending.compare_exchange(-1, signal, Ordering::SeqCst, Ordering::SeqCst);
}

#[cfg(unix)]
impl SignalFlags {
    fn triggered(&self) -> Option<i32> {
        let signal = self.pending.load(Ordering::SeqCst);
        if signal < 0 { None } else { Some(signal) }
    }
}

#[cfg(unix)]
impl SignalWatch {
    fn install() -> GenResult<Self> {
        use signal_hook::consts::signal::{SIGHUP, SIGINT, SIGTERM};
        let pending = Arc::new(std::sync::atomic::AtomicI32::new(-1));
        let mut ids = Vec::new();
        for signal in [SIGTERM, SIGHUP, SIGINT] {
            let pending_for_signal = pending.clone();
            // SAFETY: the handler only performs a lock-free atomic compare_exchange on the owned pending flag.
            let result = unsafe {
                signal_hook::low_level::register(signal, move || {
                    record_signal(&pending_for_signal, signal);
                })
            };
            match result {
                Ok(id) => ids.push(id),
                Err(error) => {
                    for id in ids {
                        signal_hook::low_level::unregister(id);
                    }
                    return Err(GenError::io(format!("register signal {signal}: {error}")));
                }
            }
        }
        for signal in [SIGTERM, SIGHUP, SIGINT] {
            unblock_signal(signal);
        }
        Ok(Self { ids, pending })
    }

    fn flags(&self) -> SignalFlags {
        SignalFlags {
            pending: self.pending.clone(),
        }
    }
}

#[cfg(unix)]
impl Drop for SignalWatch {
    fn drop(&mut self) {
        for id in self.ids.drain(..) {
            signal_hook::low_level::unregister(id);
        }
    }
}

#[cfg(unix)]
fn unblock_signal(signal: i32) {
    // SAFETY: the zeroed sigset_t is initialized with libc sigemptyset/sigaddset before pthread_sigmask reads it.
    unsafe {
        let mut set: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&mut set);
        libc::sigaddset(&mut set, signal);
        libc::pthread_sigmask(libc::SIG_UNBLOCK, &set, std::ptr::null_mut());
    }
}

enum LoopOutcome {
    Finished(Outcome),
    Signalled(i32),
}

type PanicHook = Box<dyn Fn(&std::panic::PanicHookInfo<'_>) + Sync + Send + 'static>;

fn seed_desired(manifest: &Manifest, initial: &BTreeSet<String>) -> BTreeSet<String> {
    let mut desired: BTreeSet<String> = initial
        .iter()
        .filter(|id| manifest.modules.contains_key(id.as_str()))
        .cloned()
        .collect();
    for core in manifest.core_ids() {
        desired.insert(core);
    }
    desired
}

pub fn run(wizard: Wizard) -> GenResult<Outcome> {
    let desired = seed_desired(&wizard.manifest, &wizard.initial_requested);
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
        manifest: wizard.manifest.clone(),
        rows,
        desired,
        applied: None,
        cursor: 0,
        viewport_rows: 24,
        focused: true,
        refresh_pending: false,
        action: None,
    }));
    install_shared(shared.clone())?;
    let _shared_guard = SharedGuard;
    let active = Arc::new(AtomicBool::new(true));
    let original_hook_slot: Arc<Mutex<Option<PanicHook>>> =
        Arc::new(Mutex::new(Some(std::panic::take_hook())));
    let hook_slot = original_hook_slot.clone();
    let hook_active = active.clone();
    std::panic::set_hook(Box::new(move |info| {
        if hook_active.swap(false, Ordering::SeqCst) {
            let _ = restore_terminal();
        }
        let hook = lock_mutex(&hook_slot).take();
        match hook {
            Some(hook) => {
                hook(info);
                let mut slot = lock_mutex(&hook_slot);
                if slot.is_none() {
                    *slot = Some(hook);
                }
            }
            None => {
                use std::io::Write;
                let _ = writeln!(std::io::stderr(), "panicked: {info}");
            }
        }
    }));
    let result =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run_inner(shared.clone())));
    let restore_result = restore_terminal();
    active.store(false, Ordering::SeqCst);
    let original_hook = lock_mutex(&original_hook_slot).take();
    match original_hook {
        Some(hook) => {
            std::panic::set_hook(hook);
        }
        None => {
            let _ = std::panic::take_hook();
        }
    }
    let inner = match result {
        Ok(inner) => inner,
        Err(payload) => std::panic::resume_unwind(payload),
    };
    if let Err(error) = restore_result
        && inner.is_ok()
    {
        return Err(GenError::io(format!("restore terminal: {error}")));
    }
    let loop_outcome = inner?;
    match loop_outcome {
        LoopOutcome::Finished(outcome) => Ok(outcome),
        LoopOutcome::Signalled(signal) => {
            #[cfg(unix)]
            {
                signal_hook::low_level::emulate_default_handler(signal).map_err(|error| {
                    GenError::io(format!("restore signal handler {signal}: {error}"))
                })?;
            }
            Err(GenError::io(format!(
                "wizard terminated by signal {signal}"
            )))
        }
    }
}

fn outcome_of(guard: &Shared) -> LoopOutcome {
    match guard.action {
        Some(Action::Apply) => LoopOutcome::Finished(Outcome::Apply(
            guard
                .applied
                .clone()
                .expect("apply action requires snapshot"),
        )),
        _ => LoopOutcome::Finished(Outcome::Quit),
    }
}

fn event_to_run_event(event: Event, shared: &Arc<Mutex<Shared>>) -> RunEvent {
    match event {
        Event::Key(key) if handled_key(&key) => {
            let Some((name, upper_shift)) = map_key(key.code) else {
                return RunEvent::Idle;
            };
            let mut modifiers = map_modifiers(key.modifiers);
            if upper_shift {
                modifiers.shift = true;
            }
            RunEvent::Input(Input::Key {
                key: name,
                modifiers,
                release: false,
            })
        }
        Event::Resize(_, height) => {
            set_viewport(shared, height);
            RunEvent::Input(Input::Key {
                key: "F2".to_string(),
                modifiers: Modifiers::default(),
                release: false,
            })
        }
        Event::FocusGained => {
            update_shared(shared, |guard| {
                guard.focused = true;
                guard.refresh_pending = true;
            });
            RunEvent::Input(Input::Focus(true))
        }
        Event::FocusLost => {
            update_shared(shared, |guard| {
                guard.focused = false;
            });
            RunEvent::Input(Input::Focus(false))
        }
        _ => RunEvent::Idle,
    }
}

fn run_inner(shared: Arc<Mutex<Shared>>) -> GenResult<LoopOutcome> {
    #[cfg(unix)]
    let signals = SignalWatch::install()?;
    terminal::enable_raw_mode().map_err(|e| GenError::io(format!("enable raw mode: {e}")))?;
    let mut stdout = io::stdout();
    execute!(
        stdout,
        terminal::EnterAlternateScreen,
        event::EnableFocusChange
    )
    .map_err(|e| GenError::io(format!("enter alternate screen: {e}")))?;
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal =
        Terminal::new(backend).map_err(|e| GenError::io(format!("create terminal: {e}")))?;
    terminal
        .clear()
        .map_err(|e| GenError::io(format!("clear terminal: {e}")))?;
    if let Ok(size) = terminal.size() {
        set_viewport(&shared, size.height);
    }
    let mut options = AppOptions::default();
    options.ui_sets = vec![nsh_base::registry()];
    options.cache = nsh_platform_tui::CacheOptions::off();
    let mut view = AppView::new(options);
    view.load(App::Rust(Root::new::<WizardPage>(|| ())))
        .map_err(|e| GenError::io(format!("load wizard surface: {e}")))?;
    #[cfg(unix)]
    let poll_flags = signals.flags();
    #[cfg(unix)]
    let check_flags = signals.flags();
    let poll_shared = shared.clone();
    let result = run_app(
        &mut terminal,
        &mut view,
        move |wait: Duration| -> Result<RunEvent, io::Error> {
            if shared_action(&poll_shared).is_some() {
                return Ok(RunEvent::Exit);
            }
            #[cfg(unix)]
            if poll_flags.triggered().is_some() {
                return Ok(RunEvent::Exit);
            }
            if take_refresh(&poll_shared) {
                return Ok(RunEvent::Input(Input::Key {
                    key: "F2".to_string(),
                    modifiers: Modifiers::default(),
                    release: false,
                }));
            }
            match event::poll(wait) {
                Ok(false) => return Ok(RunEvent::Idle),
                Ok(true) => {}
                Err(error) => {
                    #[cfg(unix)]
                    if poll_flags.triggered().is_some() {
                        return Ok(RunEvent::Exit);
                    }
                    return Err(error);
                }
            }
            Ok(event_to_run_event(event::read()?, &poll_shared))
        },
    );
    #[cfg(unix)]
    let pending_signal = check_flags.triggered();
    #[cfg(not(unix))]
    let pending_signal: Option<i32> = None;
    if let Some(signal) = pending_signal {
        return Ok(LoopOutcome::Signalled(signal));
    }
    if let Err(error) = result {
        return Err(GenError::io(format!("wizard terminal loop: {error}")));
    }
    let outcome = outcome_of(&lock_mutex(&shared));
    #[cfg(unix)]
    if let Some(signal) = check_flags.triggered() {
        return Ok(LoopOutcome::Signalled(signal));
    }
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_shared(desired: BTreeSet<String>) -> Shared {
        let manifest =
            crate::manifest::parse_manifest(include_bytes!("../../../modules.toml")).unwrap();
        let rows = manifest
            .sorted_modules()
            .iter()
            .map(|module| Row {
                id: module.id.clone(),
                label: module.label.clone(),
                tier: module.tier.as_str().to_string(),
                locked: module.tier == crate::manifest::Tier::Core,
                experimental: module.experimental
                    || module.tier == crate::manifest::Tier::Experimental,
            })
            .collect();
        Shared {
            title: "wizard".to_string(),
            manifest,
            rows,
            desired,
            applied: None,
            cursor: 0,
            viewport_rows: 100,
            focused: true,
            refresh_pending: false,
            action: None,
        }
    }

    #[test]
    fn renders_requested_and_auto_required_modules() {
        let manifest =
            crate::manifest::parse_manifest(include_bytes!("../../../modules.toml")).unwrap();
        let mut desired = manifest.core_ids();
        desired.insert("sign-in".to_string());
        let shared = test_shared(desired);
        let lines = render_lines(&shared);
        assert!(lines.contains("[x] sign-in"), "{lines}");
        assert!(lines.contains("[+] auth-social"));
        assert!(lines.contains("auto)"));
        assert!(lines.contains("locked"));
    }

    #[test]
    fn render_surfaces_resolution_errors() {
        let mut shared = test_shared(BTreeSet::new());
        shared.desired.insert("ghost".to_string());
        let lines = render_lines(&shared);
        assert!(lines.contains("error: unknown module ghost"));
        assert!(lines.contains("resolve the error before applying"));
    }

    #[test]
    fn render_windows_around_cursor() {
        let mut shared = test_shared(BTreeSet::new());
        shared.viewport_rows = 13;
        shared.cursor = 20;
        let lines = render_lines(&shared);
        assert!(lines.contains("more above"));
        assert!(lines.contains("more below"));
        assert!(lines.lines().count() <= 13);
    }

    #[test]
    fn render_fits_tiny_terminal() {
        let mut shared = test_shared(BTreeSet::new());
        shared.viewport_rows = 6;
        shared.cursor = 20;
        let lines = render_lines(&shared);
        assert!(lines.lines().count() <= 6, "{lines}");
        assert!(lines.contains("requested"), "{lines}");
        let mut shared = test_shared(BTreeSet::new());
        shared.viewport_rows = 6;
        shared.desired.insert("ghost".to_string());
        let lines = render_lines(&shared);
        assert!(lines.lines().count() <= 6, "{lines}");
    }

    #[test]
    fn filters_unhandled_and_repeated_keys() {
        assert!(handled_key(&KeyEvent::new(KeyCode::Up, KeyModifiers::NONE)));
        assert!(handled_key(&KeyEvent::new(
            KeyCode::Char('q'),
            KeyModifiers::NONE
        )));
        assert!(handled_key(&KeyEvent::new(
            KeyCode::Char('Q'),
            KeyModifiers::SHIFT
        )));
        assert!(handled_key(&KeyEvent::new(
            KeyCode::Char('c'),
            KeyModifiers::CONTROL
        )));
        assert!(!handled_key(&KeyEvent::new(
            KeyCode::Char('s'),
            KeyModifiers::CONTROL
        )));
        assert!(!handled_key(&KeyEvent::new_with_kind(
            KeyCode::Char('q'),
            KeyModifiers::NONE,
            KeyEventKind::Repeat
        )));
        assert!(!handled_key(&KeyEvent::new_with_kind(
            KeyCode::Char('q'),
            KeyModifiers::NONE,
            KeyEventKind::Release
        )));
        assert!(!handled_key(&KeyEvent::new(
            KeyCode::Char('q'),
            KeyModifiers::CONTROL
        )));
    }

    #[test]
    fn maps_handled_keys_to_nsh_names() {
        assert_eq!(map_key(KeyCode::Down), Some(("Down".to_string(), false)));
        assert_eq!(map_key(KeyCode::Up), Some(("Up".to_string(), false)));
        assert_eq!(map_key(KeyCode::Enter), Some(("Enter".to_string(), false)));
        assert_eq!(map_key(KeyCode::Esc), Some(("Escape".to_string(), false)));
        assert_eq!(map_key(KeyCode::Char(' ')), Some((" ".to_string(), false)));
        assert_eq!(map_key(KeyCode::Char('q')), Some(("q".to_string(), false)));
        assert_eq!(map_key(KeyCode::Char('Q')), Some(("Q".to_string(), true)));
        assert_eq!(map_key(KeyCode::Char('c')), Some(("c".to_string(), false)));
        assert_eq!(map_key(KeyCode::Char('x')), Some(("x".to_string(), false)));
        assert_eq!(map_key(KeyCode::F(1)), None);
    }

    #[test]
    fn rejects_modified_special_keys() {
        assert!(!handled_key(&KeyEvent::new(
            KeyCode::Down,
            KeyModifiers::CONTROL
        )));
        assert!(!handled_key(&KeyEvent::new(
            KeyCode::Enter,
            KeyModifiers::SHIFT
        )));
        assert!(!handled_key(&KeyEvent::new(
            KeyCode::Esc,
            KeyModifiers::CONTROL
        )));
        assert!(!handled_key(&KeyEvent::new(
            KeyCode::Char('Q'),
            KeyModifiers::SUPER
        )));
        assert!(!handled_key(&KeyEvent::new(
            KeyCode::Char('c'),
            KeyModifiers::CONTROL | KeyModifiers::SHIFT
        )));
        assert!(handled_key(&KeyEvent::new(
            KeyCode::F(2),
            KeyModifiers::NONE
        )));
        assert_eq!(map_key(KeyCode::F(2)), Some(("F2".to_string(), false)));
        assert!(!handled_key(&KeyEvent::new(
            KeyCode::Char('Q'),
            KeyModifiers::NONE
        )));
        assert!(handled_key(&KeyEvent::new(
            KeyCode::Char('q'),
            KeyModifiers::SHIFT
        )));
        assert!(!handled_key(&KeyEvent::new(
            KeyCode::Char(' '),
            KeyModifiers::SHIFT
        )));
        assert!(!handled_key(&KeyEvent::new(
            KeyCode::F(2),
            KeyModifiers::SHIFT
        )));
        assert!(!handled_key(&KeyEvent::new(
            KeyCode::Up,
            KeyModifiers::SHIFT
        )));
    }

    #[test]
    fn seed_drops_unknown_ids_and_keeps_cores() {
        let manifest =
            crate::manifest::parse_manifest(include_bytes!("../../../modules.toml")).unwrap();
        let mut initial = manifest.core_ids();
        initial.insert("ghost-module".to_string());
        initial.insert("music".to_string());
        let seeded = seed_desired(&manifest, &initial);
        assert!(!seeded.contains("ghost-module"));
        assert!(seeded.contains("music"));
        for core in manifest.core_ids() {
            assert!(seeded.contains(&core));
        }
    }

    #[test]
    fn cursor_wraps_and_tolerates_empty_rows() {
        let mut shared = test_shared(BTreeSet::new());
        let last = shared.rows.len() - 1;
        shared.cursor = last;
        move_cursor_down(&mut shared);
        assert_eq!(shared.cursor, 0);
        move_cursor_up(&mut shared);
        assert_eq!(shared.cursor, last);
        shared.rows.clear();
        shared.cursor = 0;
        move_cursor_down(&mut shared);
        move_cursor_up(&mut shared);
        assert_eq!(shared.cursor, 0);
    }

    #[test]
    fn outcome_uses_applied_snapshot_not_desired() {
        let mut shared = test_shared(BTreeSet::from(["music".to_string()]));
        shared.applied = Some(BTreeSet::from(["form".to_string()]));
        shared.action = Some(Action::Apply);
        match outcome_of(&shared) {
            LoopOutcome::Finished(Outcome::Apply(desired)) => {
                assert_eq!(desired, BTreeSet::from(["form".to_string()]));
            }
            _ => panic!("expected apply outcome, got a different outcome"),
        }
    }

    #[test]
    fn poll_mapping_covers_resize_focus_and_unhandled_keys() {
        let shared = Arc::new(Mutex::new(test_shared(BTreeSet::new())));
        let event = event_to_run_event(Event::Resize(80, 10), &shared);
        assert!(matches!(event, RunEvent::Input(Input::Key { ref key, .. }) if key == "F2"));
        assert_eq!(lock_mutex(&shared).viewport_rows, 10);
        let event = event_to_run_event(Event::FocusLost, &shared);
        assert!(matches!(event, RunEvent::Input(Input::Focus(false))));
        assert!(!lock_mutex(&shared).focused);
        let event = event_to_run_event(Event::FocusGained, &shared);
        assert!(matches!(event, RunEvent::Input(Input::Focus(true))));
        assert!(lock_mutex(&shared).focused);
        assert!(take_refresh(&shared));
        assert!(!take_refresh(&shared));
        let event = event_to_run_event(
            Event::Key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE)),
            &shared,
        );
        assert!(matches!(event, RunEvent::Idle));
        let event = event_to_run_event(
            Event::Key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)),
            &shared,
        );
        assert!(matches!(event, RunEvent::Input(Input::Key { ref key, .. }) if key == "Down"));
    }

    #[test]
    fn render_fits_terminal_boundaries() {
        for height in [1usize, 2, 3, 9, 10] {
            let mut shared = test_shared(BTreeSet::new());
            shared.viewport_rows = height;
            shared.cursor = 20;
            let lines = render_lines(&shared);
            assert!(lines.lines().count() <= height, "h={height}: {lines}");
            let mut shared = test_shared(BTreeSet::new());
            shared.viewport_rows = height;
            shared.desired.insert("ghost".to_string());
            let lines = render_lines(&shared);
            assert!(lines.lines().count() <= height, "err h={height}: {lines}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn record_signal_keeps_first_arrival() {
        let pending = std::sync::atomic::AtomicI32::new(-1);
        record_signal(&pending, 2);
        record_signal(&pending, 15);
        assert_eq!(pending.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn first_action_wins() {
        let mut shared = test_shared(BTreeSet::new());
        request_action(&mut shared, Action::Quit);
        request_action(&mut shared, Action::Apply);
        assert_eq!(shared.action, Some(Action::Quit));
    }
}
