use std::collections::BTreeSet;
use std::io;
use std::path::PathBuf;
#[cfg(unix)]
use std::sync::Arc;
#[cfg(unix)]
use std::sync::atomic::Ordering;
use std::time::Duration;

use ratatui_core::style::{Color, Modifier, Style};
use ratatui_core::terminal::Terminal;
use ratatui_core::text::{Line, Span, Text};
use ratatui_crossterm::CrosstermBackend;
use ratatui_crossterm::crossterm::event::{
    self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent,
    MouseEventKind,
};
use ratatui_crossterm::crossterm::{cursor, execute, terminal};

use crate::brand;
use crate::error::{GenError, GenResult};
use crate::icon::AppIcon;
use crate::manifest::Manifest;
use crate::plan::Wizard;

const POLL_INTERVAL: Duration = Duration::from_millis(250);
const MAX_UNDRAWN_EVENTS: usize = 64;
const MAX_WIDTH: usize = 88;
const LABEL_WIDTH: usize = 36;
const FULL_LAYOUT_MIN_HEIGHT: usize = 14;
const BANNER_MIN_HEIGHT: usize = 24;

const fn rgb(color: (u8, u8, u8)) -> Color {
    Color::Rgb(color.0, color.1, color.2)
}

const ACCENT: Style = Style::new()
    .fg(rgb(brand::ACTIVE_RGB))
    .add_modifier(Modifier::BOLD);
const STRONG: Style = Style::new().add_modifier(Modifier::BOLD);
const DIM: Style = Style::new().fg(rgb(brand::MUTED_RGB));
const RAIL: Style = Style::new().fg(rgb(brand::RAIL_RGB));
const DIAMOND: Style = Style::new().fg(rgb(brand::DIAMOND_RGB));
const LINK: Style = Style::new().fg(rgb(brand::LINK_RGB));
const PILL: Style = Style::new()
    .bg(rgb(brand::PILL_BG))
    .fg(rgb(brand::PILL_FG))
    .add_modifier(Modifier::BOLD);
const SELECTED: Style = Style::new().fg(rgb(brand::DIAMOND_RGB));
const AUTOMATIC: Style = Style::new().fg(rgb(brand::WARN_RGB));
const FAILURE: Style = Style::new().fg(rgb(brand::ERROR_RGB));
const FOCUSED: Style = Style::new()
    .bg(rgb(brand::PILL_BG))
    .fg(rgb(brand::PILL_FG))
    .add_modifier(Modifier::BOLD);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Apply {
        modules: BTreeSet<String>,
        project: Option<NewProject>,
    },
    Quit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewProject {
    pub name: String,
    pub app_id: Option<String>,
    pub icon: Option<PathBuf>,
    pub dir: PathBuf,
}

pub enum Destination {
    Folder(PathBuf),
    ParentFolder(PathBuf),
}

pub struct Details {
    name: String,
    app_id: String,
    icon: String,
    destination: Destination,
    focus: Field,
    error: Option<(Field, String)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Field {
    Name,
    AppId,
    Icon,
}

const FIELDS: [Field; 3] = [Field::Name, Field::AppId, Field::Icon];

impl Details {
    pub fn new(
        name: &str,
        app_id: Option<&str>,
        icon: Option<PathBuf>,
        destination: Destination,
    ) -> Self {
        Self {
            name: name.to_string(),
            app_id: app_id.unwrap_or_default().to_string(),
            icon: icon.map_or_else(String::new, |path| path.display().to_string()),
            destination,
            focus: Field::Name,
            error: None,
        }
    }

    pub fn project_dir(&self) -> GenResult<PathBuf> {
        match &self.destination {
            Destination::Folder(dir) => Ok(dir.clone()),
            Destination::ParentFolder(parent) => {
                Ok(parent.join(crate::paths::slugify(self.name.trim())?))
            }
        }
    }

    fn check(&self) -> Result<NewProject, (Field, String)> {
        let at = |field: Field| move |error: GenError| (field, error.message);
        let name = self.name.trim().to_string();
        crate::paths::derive_names(&name).map_err(at(Field::Name))?;
        let app_id = Some(self.app_id.trim().to_string()).filter(|app_id| !app_id.is_empty());
        if let Some(app_id) = &app_id {
            crate::paths::validate_app_id(app_id).map_err(at(Field::AppId))?;
        }
        let icon = typed_path(&self.icon);
        if let Some(icon) = &icon {
            AppIcon::load(icon).map_err(at(Field::Icon))?;
        }
        let dir = self.project_dir().map_err(at(Field::Name))?;
        crate::cli::check_target_is_free(&dir).map_err(at(Field::Name))?;
        Ok(NewProject {
            name,
            app_id,
            icon,
            dir,
        })
    }

    fn value(&self, field: Field) -> &str {
        match field {
            Field::Name => &self.name,
            Field::AppId => &self.app_id,
            Field::Icon => &self.icon,
        }
    }

    fn focused_value(&mut self) -> &mut String {
        self.error = None;
        match self.focus {
            Field::Name => &mut self.name,
            Field::AppId => &mut self.app_id,
            Field::Icon => &mut self.icon,
        }
    }

    fn fail(&mut self, error: (Field, String)) {
        self.focus = error.0;
        self.error = Some(error);
    }

    fn placeholder(&self, field: Field) -> String {
        match field {
            Field::Name => "my-app".to_string(),
            Field::AppId => crate::paths::derive_names(self.name.trim())
                .map_or_else(|_| "com.example.my-app".to_string(), |names| names.app_id),
            Field::Icon => "path to a square SVG or PNG".to_string(),
        }
    }

    fn move_focus(&mut self, step: usize) {
        let index = FIELDS
            .iter()
            .position(|field| *field == self.focus)
            .unwrap_or_default();
        self.focus = FIELDS[(index + step) % FIELDS.len()];
    }
}

impl Field {
    fn title(self) -> &'static str {
        match self {
            Self::Name => "App name",
            Self::AppId => "Bundle ID (optional)",
            Self::Icon => "App icon (optional)",
        }
    }

    fn help(self) -> &'static str {
        match self {
            Self::Name => "Shown to people. The folder and crate names come from it.",
            Self::AppId => "Like org.example.app. Leave it empty to use the one shown.",
            Self::Icon => {
                "One file makes the macOS, Windows and Linux icons. Empty keeps the default."
            }
        }
    }
}

fn typed_path(text: &str) -> Option<PathBuf> {
    let text = text.trim();
    let unquoted = ['\'', '"']
        .iter()
        .find_map(|quote| text.strip_prefix(*quote)?.strip_suffix(*quote));
    let path = match unquoted {
        Some(path) => path.to_string(),
        None if cfg!(windows) => text.to_string(),
        None => without_shell_escapes(text),
    };
    if path.is_empty() {
        return None;
    }
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"));
    match (path.strip_prefix("~/"), home) {
        (Some(rest), Some(home)) => Some(PathBuf::from(home).join(rest)),
        _ => Some(PathBuf::from(path)),
    }
}

fn without_shell_escapes(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(ch) = chars.next() {
        out.push(if ch == '\\' {
            chars.next().unwrap_or(ch)
        } else {
            ch
        });
    }
    out
}

struct Row {
    id: String,
    label: String,
    group: String,
    experimental: bool,
}

struct Picker {
    heading: String,
    location: String,
    preset: String,
    details: Option<Details>,
    editing_details: bool,
    manifest: Manifest,
    rows: Vec<Row>,
    desired: BTreeSet<String>,
    cursor: usize,
}

fn rows_of(manifest: &Manifest) -> Vec<Row> {
    manifest
        .groups()
        .into_iter()
        .flat_map(|group| group.modules)
        .map(|module| Row {
            id: module.id.clone(),
            label: module.label.clone(),
            group: module.group.clone(),
            experimental: module.is_experimental(),
        })
        .collect()
}

fn row_line(picker: &Picker, index: usize, resolved: &BTreeSet<String>) -> Line<'static> {
    let row = &picker.rows[index];
    let (mark, mark_style) = if picker.desired.contains(&row.id) {
        ("[✓]", SELECTED)
    } else if resolved.contains(&row.id) {
        ("[+]", AUTOMATIC)
    } else {
        ("[ ]", DIM)
    };
    let note = if mark == "[+]" {
        let needed_by = picker.manifest.dependents(resolved, &row.id);
        format!("needed by {}", picker.manifest.labels(&needed_by))
    } else if row.experimental {
        "experimental".to_string()
    } else {
        String::new()
    };
    let label = format!(" {:<LABEL_WIDTH$} ", row.label);
    if index == picker.cursor {
        Line::from(vec![
            Span::styled("│", RAIL),
            Span::raw(" "),
            Span::styled(format!(" > {mark}{label}{note}"), FOCUSED),
        ])
    } else {
        Line::from(vec![
            Span::styled("│", RAIL),
            Span::raw("   "),
            Span::styled(mark, mark_style),
            Span::raw(label),
            Span::styled(note, DIM),
        ])
    }
}

fn list_lines_with_map(
    picker: &Picker,
    resolved: &BTreeSet<String>,
) -> (Vec<Line<'static>>, Vec<Option<usize>>, usize) {
    let mut lines = Vec::new();
    let mut map = Vec::new();
    let mut focused_line = 0;
    let mut group = "";
    for (index, row) in picker.rows.iter().enumerate() {
        if row.group != group {
            group = &row.group;
            if !lines.is_empty() {
                lines.push(Line::styled("│", RAIL));
                map.push(None);
            }
            lines.push(Line::from(vec![
                Span::styled("│", RAIL),
                Span::raw("  "),
                Span::styled(group.to_uppercase(), ACCENT),
            ]));
            map.push(None);
        }
        if index == picker.cursor {
            focused_line = lines.len();
        }
        lines.push(row_line(picker, index, resolved));
        map.push(Some(index));
    }
    (lines, map, focused_line)
}

const PRESETS: [(&str, &str); 3] = [
    ("minimal", "Minimal"),
    ("standard", "Standard"),
    ("full", "Full"),
];

fn apply_preset(picker: &mut Picker, preset: &str) {
    if let Ok(mut requested) = crate::resolve::preset_requested(&picker.manifest, preset) {
        requested.extend(picker.manifest.core_ids());
        picker.desired = requested;
        picker.preset = preset.to_string();
        if let Some(details) = &picker.details {
            let name = details.name.trim();
            if !name.is_empty() {
                picker.heading = format!("{name} ({preset})");
            }
        }
    }
}

fn preset_line(active: &str) -> (Line<'static>, Vec<(&'static str, usize, usize)>) {
    let mut spans = vec![
        Span::styled("│", RAIL),
        Span::raw("  "),
        Span::styled("Preset ", DIM),
    ];
    let mut col = "│  Preset ".chars().count();
    let mut hits = Vec::with_capacity(PRESETS.len());
    for (id, label) in PRESETS {
        spans.push(Span::raw(" "));
        col += 1;
        let text = format!(" {label} ");
        let width = text.chars().count();
        hits.push((id, col, col + width));
        let style = if id == active { PILL } else { DIM };
        spans.push(Span::styled(text, style));
        col += width;
    }
    spans.push(Span::styled("   1/2/3", DIM));
    (Line::from(spans), hits)
}

fn scrolled_with_map(
    lines: Vec<Line<'static>>,
    row_indices: Vec<Option<usize>>,
    focused_line: usize,
    width: usize,
    height: usize,
) -> (Vec<Line<'static>>, Vec<Option<usize>>) {
    let total = lines.len();
    let overflows = total > height;
    let start = if focused_line <= height / 2 {
        0
    } else {
        (focused_line - height / 2).min(total.saturating_sub(height))
    };
    let thumb_height = (height * height / total.max(1)).max(1);
    let thumb_start = if overflows {
        start * height.saturating_sub(thumb_height) / (total - height)
    } else {
        0
    };
    let text_width = width.saturating_sub(2);
    let visible_lines = lines
        .into_iter()
        .skip(start)
        .take(height)
        .enumerate()
        .map(|(offset, line)| {
            let mut line = fit(line, text_width);
            if overflows {
                let in_thumb = (thumb_start..thumb_start + thumb_height).contains(&offset);
                let (bar, style) = if in_thumb {
                    ("┃", ACCENT)
                } else {
                    ("│", DIM)
                };
                line.spans.push(Span::styled(" ", Style::reset()));
                line.spans
                    .push(Span::styled(bar, Style::reset().patch(style)));
            }
            line
        })
        .collect();
    let visible_rows = row_indices.into_iter().skip(start).take(height).collect();
    (visible_lines, visible_rows)
}

fn fit(line: Line<'static>, width: usize) -> Line<'static> {
    let style = line.style;
    let mut remaining = width;
    let mut spans: Vec<Span<'static>> = Vec::new();
    for span in line.spans {
        let text: String = span.content.chars().take(remaining).collect();
        remaining -= text.chars().count();
        spans.push(Span::styled(text, style.patch(span.style)));
    }
    spans.push(Span::styled(" ".repeat(remaining), style));
    Line::from(spans)
}

fn focus_detail(picker: &Picker, resolved: &BTreeSet<String>) -> String {
    let Some(row) = picker.rows.get(picker.cursor) else {
        return String::new();
    };
    if resolved.contains(&row.id) {
        let needed_by = picker.manifest.dependents(resolved, &row.id);
        return if needed_by.is_empty() {
            format!("{} is selected.", row.label)
        } else {
            format!(
                "{} stays in: needed by {}.",
                row.label,
                picker.manifest.labels(&needed_by)
            )
        };
    }
    let mut with_row = picker.desired.clone();
    with_row.insert(row.id.clone());
    match crate::resolve::resolve(&picker.manifest, &with_row) {
        Ok(resolution) => {
            let extra: Vec<&String> = resolution
                .resolved
                .difference(resolved)
                .filter(|id| **id != row.id)
                .collect();
            if extra.is_empty() {
                format!("{} adds nothing else.", row.label)
            } else {
                format!("{} also adds {}.", row.label, picker.manifest.labels(extra))
            }
        }
        Err(error) => error.to_string(),
    }
}

fn key_hints(hints: &[(&'static str, &'static str)]) -> Line<'static> {
    let mut spans = vec![Span::raw(" ")];
    for (key, action) in hints {
        spans.push(Span::styled(*key, ACCENT));
        spans.push(Span::raw(format!(" {action}    ")));
    }
    Line::from(spans)
}

#[derive(Default)]
struct HitMap {
    body_start: usize,
    row_at_body_offset: Vec<Option<usize>>,
    preset_row: Option<usize>,
    presets: Vec<(&'static str, usize, usize)>,
    field_at_body_offset: Vec<Option<Field>>,
}

fn field_lines_with_map(
    details: &Details,
    width: usize,
) -> (Vec<Line<'static>>, Vec<Option<Field>>, usize) {
    let mut lines = Vec::new();
    let mut map = Vec::new();
    let mut focused_line = 0;
    for field in FIELDS {
        let focused = field == details.focus;
        if !lines.is_empty() {
            lines.push(Line::styled("│", RAIL));
            map.push(None);
        }
        let node = if focused {
            Span::styled("◆", ACCENT)
        } else {
            Span::styled("◇", DIAMOND)
        };
        let title_style = if focused { ACCENT } else { STRONG };
        lines.push(Line::from(vec![
            node,
            Span::raw("  "),
            Span::styled(field.title(), title_style),
        ]));
        map.push(Some(field));
        let value = details.value(field);
        let hidden = (value.chars().count() + 8).saturating_sub(width);
        let shown: String = value.chars().skip(hidden).collect();
        let mut spans = vec![
            Span::styled("│", RAIL),
            Span::styled(if focused { " > " } else { "  " }, ACCENT),
        ];
        if focused {
            spans.push(Span::raw(shown));
            spans.push(Span::styled(" ", FOCUSED));
        } else if !value.is_empty() {
            spans.push(Span::styled(shown, DIM));
        }
        if value.is_empty() {
            spans.push(Span::styled(details.placeholder(field), DIM));
        }
        if focused {
            focused_line = lines.len();
        }
        lines.push(Line::from(spans));
        map.push(Some(field));
        if let Some((_, error)) = details.error.as_ref().filter(|(at, _)| *at == field) {
            focused_line = lines.len();
            lines.push(Line::from(vec![
                Span::styled("▲", FAILURE),
                Span::raw("  "),
                Span::styled(error.clone(), FAILURE),
            ]));
            map.push(Some(field));
        }
    }
    (lines, map, focused_line)
}

fn banner_lines() -> Vec<Line<'static>> {
    let mut lines = Vec::with_capacity(brand::BANNER_ROWS.len() + 3);
    for (row, color) in brand::BANNER_ROWS.iter().zip(brand::BANNER_RGB) {
        lines.push(Line::styled(
            format!("  {row}"),
            Style::new().fg(rgb(color)),
        ));
    }
    lines.push(Line::default());
    lines.push(Line::from(vec![
        Span::styled(
            format!("  v{}", brand::VERSION),
            Style::new().fg(rgb(brand::ACTIVE_RGB)),
        ),
        Span::styled(format!(" · {}   ", brand::TAGLINE), DIM),
        Span::styled(brand::WEBSITE, LINK),
    ]));
    lines.push(Line::default());
    lines
}

fn pill_header(label: &str, subtitle: String) -> Vec<Line<'static>> {
    vec![
        Line::from(vec![
            Span::styled("┌", RAIL),
            Span::raw("  "),
            Span::styled(format!(" {label} "), PILL),
            Span::raw("  "),
            Span::styled(subtitle, DIM),
        ]),
        Line::styled("│", RAIL),
    ]
}

fn title_line(heading: String) -> Line<'static> {
    Line::from(vec![
        Span::styled(" gpui-starter ", PILL),
        Span::raw("  "),
        Span::styled(heading, STRONG),
    ])
}

fn rail_end(line: Line<'static>) -> Line<'static> {
    let style = line.style;
    let mut spans = Vec::with_capacity(line.spans.len() + 2);
    spans.push(Span::styled("└", RAIL));
    spans.push(Span::raw(" "));
    for span in line.spans {
        spans.push(Span::styled(span.content, style.patch(span.style)));
    }
    Line::from(spans)
}

fn details_view_with_map(
    details: &Details,
    preset: &str,
    width: usize,
    height: usize,
) -> (Vec<Line<'static>>, HitMap) {
    let width = width.min(MAX_WIDTH);
    let message = match &details.error {
        Some((_, error)) if height < FULL_LAYOUT_MIN_HEIGHT => {
            Line::styled(format!(" error: {error}"), FAILURE)
        }
        _ => Line::styled(format!(" {}", details.focus.help()), DIM),
    };
    let title = title_line(format!("New project ({preset})"));
    let location = details.project_dir().map_or_else(
        |_| String::new(),
        |dir| format!(" Creates {}", dir.display()),
    );
    let (header, footer) = if height >= FULL_LAYOUT_MIN_HEIGHT {
        let mut header = Vec::new();
        if height >= BANNER_MIN_HEIGHT {
            header.extend(banner_lines());
        }
        header.extend(pill_header(
            "gpui-starter init",
            format!("preset: {preset}  {location}"),
        ));
        (
            header,
            vec![
                Line::styled("│", RAIL),
                rail_end(message),
                key_hints(&[("↑↓", "move"), ("enter", "choose modules"), ("esc", "quit")]),
            ],
        )
    } else {
        match height {
            0 => (vec![], vec![]),
            1 => (vec![], vec![message]),
            _ => (vec![title], vec![message]),
        }
    };
    let (body, field_map, focused_line) = field_lines_with_map(details, width);
    let body_start = header.len();
    let body_height = height.saturating_sub(header.len() + footer.len());
    let body_end = header.len() + body_height;
    let mut lines = header;
    let mut visible_fields = Vec::new();
    if body_height > 0 {
        let (vis_lines, vis_map) = scrolled_with_map(
            body,
            field_map
                .into_iter()
                .map(|f| f.map(|x| x as usize))
                .collect(),
            focused_line,
            width,
            body_height,
        );
        lines.extend(vis_lines);
        visible_fields = vis_map
            .into_iter()
            .map(|item| item.map(|i| FIELDS[i]))
            .collect();
    }
    lines.resize(body_end, Line::default());
    lines.extend(footer);
    (
        lines,
        HitMap {
            body_start,
            field_at_body_offset: visible_fields,
            ..HitMap::default()
        },
    )
}

fn view_with_map(picker: &Picker, width: usize, height: usize) -> (Vec<Line<'static>>, HitMap) {
    if picker.editing_details
        && let Some(details) = &picker.details
    {
        return details_view_with_map(details, &picker.preset, width, height);
    }
    let width = width.min(MAX_WIDTH);
    let (resolved, error) = match crate::resolve::resolve(&picker.manifest, &picker.desired) {
        Ok(resolution) => (resolution.resolved, None),
        Err(error) => (picker.desired.clone(), Some(error.to_string())),
    };
    let summary = match &error {
        Some(error) => Line::styled(format!(" error: {error}"), FAILURE),
        None => {
            let automatic = resolved.difference(&picker.desired).count();
            let mut spans = vec![Span::styled(format!(" {} modules", resolved.len()), STRONG)];
            if automatic > 0 {
                spans.push(Span::styled(
                    format!("  {automatic} added automatically"),
                    AUTOMATIC,
                ));
            }
            Line::from(spans)
        }
    };
    let title = title_line(picker.heading.clone());
    let hints: &[_] = if picker.details.is_some() {
        &[
            ("↑↓", "move"),
            ("space", "toggle"),
            ("1/2/3", "preset"),
            ("←", "details"),
            ("enter", "create"),
            ("q", "quit"),
        ]
    } else {
        &[
            ("↑↓", "move"),
            ("space", "toggle"),
            ("1/2/3", "preset"),
            ("enter", "apply"),
            ("q", "quit"),
        ]
    };
    let mut preset_row = None;
    let mut preset_hits = Vec::new();
    let (header, footer) = if height >= FULL_LAYOUT_MIN_HEIGHT {
        let detail = match &error {
            Some(_) => "Change the selection to continue.".to_string(),
            None => focus_detail(picker, &resolved),
        };
        let badge = if picker.details.is_some() {
            "gpui-starter init"
        } else {
            "gpui-starter edit"
        };
        let mut header = Vec::new();
        if height >= BANNER_MIN_HEIGHT {
            header.extend(banner_lines());
        }
        header.extend(pill_header(
            badge,
            format!("{} · {}", picker.heading, picker.location),
        ));
        let (presets_line, hits) = preset_line(&picker.preset);
        preset_row = Some(header.len());
        preset_hits = hits;
        header.push(presets_line);
        header.push(Line::styled("│", RAIL));
        header.push(Line::from(vec![
            Span::styled("◇", DIAMOND),
            Span::raw("  "),
            Span::styled("Pick modules", STRONG),
        ]));
        (
            header,
            vec![
                Line::styled("│", RAIL),
                Line::from(vec![
                    Span::styled("│", RAIL),
                    Span::raw(format!("  {detail}")),
                ]),
                Line::from(vec![
                    Span::styled("│", RAIL),
                    Span::styled(
                        format!(
                            "  Always included: {}",
                            picker.manifest.labels(&picker.manifest.core_ids())
                        ),
                        DIM,
                    ),
                ]),
                rail_end(summary),
                key_hints(hints),
            ],
        )
    } else {
        match height {
            0 => (vec![], vec![]),
            1 => (vec![], vec![summary]),
            _ => (vec![title], vec![summary]),
        }
    };
    let (body, row_map, focused_line) = list_lines_with_map(picker, &resolved);
    let body_start = header.len();
    let body_height = height.saturating_sub(header.len() + footer.len());
    let body_end = header.len() + body_height;
    let mut lines = header;
    let mut visible_rows = Vec::new();
    if body_height > 0 {
        let (vis_lines, vis_map) =
            scrolled_with_map(body, row_map, focused_line, width, body_height);
        lines.extend(vis_lines);
        visible_rows = vis_map;
    }
    lines.resize(body_end, Line::default());
    lines.extend(footer);
    (
        lines,
        HitMap {
            body_start,
            row_at_body_offset: visible_rows,
            preset_row,
            presets: preset_hits,
            ..HitMap::default()
        },
    )
}

#[cfg(test)]
fn view(picker: &Picker, width: usize, height: usize) -> Vec<Line<'static>> {
    view_with_map(picker, width, height).0
}

fn move_cursor_down(guard: &mut Picker) {
    if !guard.rows.is_empty() {
        guard.cursor = (guard.cursor + 1) % guard.rows.len();
    }
}

fn move_cursor_up(guard: &mut Picker) {
    if !guard.rows.is_empty() {
        guard.cursor = if guard.cursor == 0 {
            guard.rows.len() - 1
        } else {
            guard.cursor - 1
        };
    }
}

fn toggle(picker: &mut Picker) {
    if let Some(row) = picker.rows.get(picker.cursor)
        && !picker.desired.remove(&row.id)
    {
        picker.desired.insert(row.id.clone());
    }
}

enum DetailsStep {
    Stay,
    Continue(NewProject),
    Quit,
}

fn edit_details(details: &mut Details, key: &KeyEvent) -> DetailsStep {
    match (key.code, key.modifiers) {
        (KeyCode::Esc, _) | (KeyCode::Char('c'), KeyModifiers::CONTROL) => {
            return DetailsStep::Quit;
        }
        (KeyCode::Down | KeyCode::Tab, _) => details.move_focus(1),
        (KeyCode::Up | KeyCode::BackTab, _) => details.move_focus(FIELDS.len() - 1),
        (KeyCode::Backspace, _) => {
            details.focused_value().pop();
        }
        (KeyCode::Char('u'), KeyModifiers::CONTROL) => details.focused_value().clear(),
        (KeyCode::Char(ch), modifiers)
            if !modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
                || modifiers.contains(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
        {
            details.focused_value().push(ch);
        }
        (KeyCode::Enter, _) => match details.check() {
            Ok(project) => return DetailsStep::Continue(project),
            Err(error) => details.fail(error),
        },
        _ => {}
    }
    DetailsStep::Stay
}

fn handle_key(picker: &mut Picker, key: &KeyEvent) -> Option<Outcome> {
    if key.kind == KeyEventKind::Release {
        return None;
    }
    if picker.editing_details
        && let Some(details) = &mut picker.details
    {
        match edit_details(details, key) {
            DetailsStep::Stay => {}
            DetailsStep::Quit => return Some(Outcome::Quit),
            DetailsStep::Continue(project) => {
                picker.heading = format!("{} ({})", project.name, picker.preset);
                picker.location = project.dir.display().to_string();
                picker.editing_details = false;
            }
        }
        return None;
    }
    match (key.code, key.modifiers) {
        (KeyCode::Left, KeyModifiers::NONE) if picker.details.is_some() => {
            picker.editing_details = true;
        }
        (KeyCode::Down, KeyModifiers::NONE) => move_cursor_down(picker),
        (KeyCode::Up, KeyModifiers::NONE) => move_cursor_up(picker),
        (KeyCode::Char('1'), KeyModifiers::NONE) => apply_preset(picker, "minimal"),
        (KeyCode::Char('2'), KeyModifiers::NONE) => apply_preset(picker, "standard"),
        (KeyCode::Char('3'), KeyModifiers::NONE) => apply_preset(picker, "full"),
        (KeyCode::Char(' '), KeyModifiers::NONE) => toggle(picker),
        (KeyCode::Enter, KeyModifiers::NONE)
            if crate::resolve::resolve(&picker.manifest, &picker.desired).is_ok() =>
        {
            let project = match &mut picker.details {
                None => None,
                Some(details) => match details.check() {
                    Ok(project) => Some(project),
                    Err(error) => {
                        details.fail(error);
                        picker.editing_details = true;
                        return None;
                    }
                },
            };
            return Some(Outcome::Apply {
                modules: picker.desired.clone(),
                project,
            });
        }
        (KeyCode::Char('q' | 'Q'), KeyModifiers::NONE | KeyModifiers::SHIFT)
        | (KeyCode::Esc, KeyModifiers::NONE)
        | (KeyCode::Char('c'), KeyModifiers::CONTROL) => return Some(Outcome::Quit),
        _ => {}
    }
    None
}

fn handle_mouse(picker: &mut Picker, mouse: &MouseEvent, map: &HitMap) -> bool {
    match mouse.kind {
        MouseEventKind::ScrollDown => {
            if !picker.editing_details {
                move_cursor_down(picker);
            } else if let Some(details) = &mut picker.details {
                details.move_focus(1);
            }
        }
        MouseEventKind::ScrollUp => {
            if !picker.editing_details {
                move_cursor_up(picker);
            } else if let Some(details) = &mut picker.details {
                details.move_focus(FIELDS.len() - 1);
            }
        }
        MouseEventKind::Down(MouseButton::Left) => {
            let row = usize::from(mouse.row);
            let col = usize::from(mouse.column);
            if picker.editing_details {
                if let Some(details) = &mut picker.details
                    && let Some(offset) = row.checked_sub(map.body_start)
                    && let Some(Some(field)) = map.field_at_body_offset.get(offset)
                {
                    details.focus = *field;
                }
                return true;
            }
            if map.preset_row == Some(row) {
                for &(preset, start, end) in &map.presets {
                    if (start..end).contains(&col) {
                        apply_preset(picker, preset);
                        return true;
                    }
                }
            }
            if let Some(offset) = row.checked_sub(map.body_start)
                && let Some(Some(index)) = map.row_at_body_offset.get(offset)
            {
                picker.cursor = *index;
                toggle(picker);
            }
        }
        _ => return false,
    }
    true
}

fn restore_terminal() -> io::Result<()> {
    let modes = execute!(
        io::stdout(),
        event::DisableMouseCapture,
        terminal::LeaveAlternateScreen,
        cursor::Show
    );
    let raw = terminal::disable_raw_mode();
    modes.and(raw)
}

struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = restore_terminal();
    }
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

enum LoopOutcome {
    Finished(Outcome),
    #[cfg(unix)]
    Signalled(i32),
}

pub fn run(wizard: Wizard, details: Option<Details>) -> GenResult<Outcome> {
    let mut picker = Picker {
        heading: format!("Edit {}", wizard.meta.name),
        location: wizard.project_dir.display().to_string(),
        preset: wizard.meta.preset,
        editing_details: details.is_some(),
        details,
        rows: rows_of(&wizard.manifest),
        desired: seed_desired(&wizard.manifest, &wizard.initial_requested),
        manifest: wizard.manifest,
        cursor: 0,
    };
    #[cfg(unix)]
    let signals = SignalWatch::install()?;
    #[cfg(unix)]
    let outcome = pick(&mut picker, &signals.flags());
    #[cfg(not(unix))]
    let outcome = pick(&mut picker);
    match outcome? {
        LoopOutcome::Finished(outcome) => Ok(outcome),
        #[cfg(unix)]
        LoopOutcome::Signalled(signal) => {
            signal_hook::low_level::emulate_default_handler(signal).map_err(|error| {
                GenError::io(format!("restore signal handler {signal}: {error}"))
            })?;
            Err(GenError::io(format!(
                "wizard terminated by signal {signal}"
            )))
        }
    }
}

fn pick(picker: &mut Picker, #[cfg(unix)] signals: &SignalFlags) -> GenResult<LoopOutcome> {
    terminal::enable_raw_mode()?;
    let _guard = TerminalGuard;
    execute!(
        io::stdout(),
        terminal::EnterAlternateScreen,
        cursor::Hide,
        event::EnableMouseCapture
    )?;
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    let mut size = terminal::size()?;
    event_loop(
        picker,
        |wait| {
            // why: crossterm loses a resize signal that becomes ready in the same poll as input.
            let current = terminal::size()?;
            if current != size {
                size = current;
                return Ok(Some(Event::Resize(current.0, current.1)));
            }
            next_event(wait)
        },
        |picker| {
            let mut hit_map = HitMap::default();
            terminal.draw(|frame| {
                let area = frame.area();
                let (lines, map) = view_with_map(picker, area.width.into(), area.height.into());
                hit_map = map;
                frame.render_widget(Text::from(lines), area);
            })?;
            Ok(hit_map)
        },
        || {
            #[cfg(unix)]
            if let Some(signal) = signals.triggered() {
                return Some(LoopOutcome::Signalled(signal));
            }
            None
        },
    )
}

fn next_event(wait: Duration) -> GenResult<Option<Event>> {
    let ready = match event::poll(wait) {
        Err(error) if error.kind() != io::ErrorKind::Interrupted => return Err(error.into()),
        ready => ready.unwrap_or(false),
    };
    Ok(if ready { Some(event::read()?) } else { None })
}

fn event_loop(
    picker: &mut Picker,
    mut next_event: impl FnMut(Duration) -> GenResult<Option<Event>>,
    mut draw: impl FnMut(&Picker) -> GenResult<HitMap>,
    mut interrupted: impl FnMut() -> Option<LoopOutcome>,
) -> GenResult<LoopOutcome> {
    let mut hit_map = HitMap::default();
    let mut undrawn = MAX_UNDRAWN_EVENTS;
    loop {
        if let Some(outcome) = interrupted() {
            return Ok(outcome);
        }
        let waiting = if (1..MAX_UNDRAWN_EVENTS).contains(&undrawn) {
            next_event(Duration::ZERO)?
        } else {
            None
        };
        let event = match waiting {
            Some(event) => Some(event),
            None => {
                if undrawn > 0 {
                    hit_map = draw(picker)?;
                    undrawn = 0;
                }
                next_event(POLL_INTERVAL)?
            }
        };
        let Some(event) = event else {
            continue;
        };
        let changed = match event {
            Event::Key(key) => {
                if let Some(outcome) = handle_key(picker, &key) {
                    return Ok(LoopOutcome::Finished(outcome));
                }
                key.kind != KeyEventKind::Release
            }
            Event::Mouse(mouse) => {
                if undrawn > 0 && mouse.kind == MouseEventKind::Down(MouseButton::Left) {
                    hit_map = draw(picker)?;
                    undrawn = 0;
                }
                handle_mouse(picker, &mouse, &hit_map)
            }
            Event::Resize(..) => true,
            _ => false,
        };
        if changed || undrawn > 0 {
            undrawn += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_picker(desired: BTreeSet<String>) -> Picker {
        let manifest =
            crate::manifest::parse_manifest(include_bytes!("../../../modules.toml")).unwrap();
        Picker {
            heading: "New project: demo (standard)".to_string(),
            location: "projects/demo".to_string(),
            preset: "standard".to_string(),
            details: None,
            editing_details: false,
            rows: rows_of(&manifest),
            manifest,
            desired,
            cursor: 0,
        }
    }

    fn screen(picker: &Picker, height: usize) -> String {
        view(picker, 80, height)
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn focus(picker: &mut Picker, id: &str) {
        picker.cursor = picker.rows.iter().position(|row| row.id == id).unwrap();
    }

    fn press(picker: &mut Picker, code: KeyCode, modifiers: KeyModifiers) -> Option<Outcome> {
        handle_key(picker, &KeyEvent::new(code, modifiers))
    }

    #[test]
    fn space_toggles_every_row_the_cursor_can_reach() {
        let mut picker = test_picker(BTreeSet::new());
        picker.desired = picker.manifest.core_ids();
        let core = picker.desired.clone();
        for index in 0..picker.rows.len() {
            picker.cursor = index;
            let id = picker.rows[index].id.clone();
            press(&mut picker, KeyCode::Char(' '), KeyModifiers::NONE);
            assert!(picker.desired.contains(&id), "{id}");
            press(&mut picker, KeyCode::Char(' '), KeyModifiers::NONE);
            assert_eq!(picker.desired, core, "{id}");
        }
    }

    fn new_project_picker(parent: &std::path::Path) -> Picker {
        let mut picker = test_picker(BTreeSet::new());
        picker.desired = picker.manifest.core_ids();
        picker.details = Some(Details::new(
            "",
            None,
            None,
            Destination::ParentFolder(parent.to_path_buf()),
        ));
        picker.editing_details = true;
        picker
    }

    fn type_text(picker: &mut Picker, text: &str) {
        for ch in text.chars() {
            press(picker, KeyCode::Char(ch), KeyModifiers::NONE);
        }
    }

    #[test]
    fn bundle_id_and_icon_may_stay_empty() {
        let parent = std::env::temp_dir().join("gpui-starter-no-such-folder");
        let mut picker = new_project_picker(&parent);
        type_text(&mut picker, "Quick Notes");
        assert!(screen(&picker, 24).contains("com.example.quick-notes"));
        press(&mut picker, KeyCode::Enter, KeyModifiers::NONE);
        assert!(!picker.editing_details);
        let project = NewProject {
            name: "Quick Notes".to_string(),
            app_id: None,
            icon: None,
            dir: parent.join("quick-notes"),
        };
        assert_eq!(
            press(&mut picker, KeyCode::Enter, KeyModifiers::NONE),
            Some(Outcome::Apply {
                modules: picker.desired.clone(),
                project: Some(project),
            })
        );
    }

    #[test]
    fn bad_details_keep_the_details_step_open() {
        let mut picker = new_project_picker(&std::env::temp_dir());
        press(&mut picker, KeyCode::Enter, KeyModifiers::NONE);
        assert!(picker.editing_details);
        type_text(&mut picker, "gpui-starter-no-such-folder");
        for (field, bad) in [(Field::AppId, "notes"), (Field::Icon, "/no/such/icon.png")] {
            press(&mut picker, KeyCode::Tab, KeyModifiers::NONE);
            type_text(&mut picker, bad);
            press(&mut picker, KeyCode::Up, KeyModifiers::NONE);
            press(&mut picker, KeyCode::Enter, KeyModifiers::NONE);
            assert!(picker.editing_details);
            let details = picker.details.as_ref().unwrap();
            assert!(details.focus == field);
            let error = details.error.as_ref().unwrap().1.clone();
            let screen = screen(&picker, 24);
            let below_the_value = format!("> {bad} \n");
            let shown = screen.lines().map(str::trim_end).collect::<Vec<_>>();
            let at = shown
                .iter()
                .position(|line| line.contains(below_the_value.trim()))
                .unwrap();
            let shown_error = shown[at + 1].trim().trim_start_matches('▲').trim();
            assert!(error.starts_with(shown_error), "{shown:#?}");
            press(&mut picker, KeyCode::Char('u'), KeyModifiers::CONTROL);
        }
        press(&mut picker, KeyCode::Enter, KeyModifiers::NONE);
        assert!(!picker.editing_details);
        press(&mut picker, KeyCode::Left, KeyModifiers::NONE);
        assert!(picker.editing_details);
    }

    #[cfg(unix)]
    #[test]
    fn a_path_dropped_on_the_terminal_is_unescaped() {
        for text in ["/a/my\\ logo.png", "'/a/my logo.png'", " /a/my logo.png "] {
            assert_eq!(typed_path(text), Some(PathBuf::from("/a/my logo.png")));
        }
        assert_eq!(typed_path("  "), None);
    }

    #[test]
    fn details_fill_the_terminal() {
        let picker = new_project_picker(&std::env::temp_dir());
        for height in 0..=60 {
            assert_eq!(view(&picker, 80, height).len(), height);
        }
    }

    #[test]
    fn every_module_is_a_row_or_always_included() {
        let picker = test_picker(BTreeSet::new());
        let mut shown = picker.manifest.core_ids();
        shown.extend(picker.rows.iter().map(|row| row.id.clone()));
        assert!(shown.iter().eq(picker.manifest.modules.keys()));
    }

    #[test]
    fn unchecking_a_required_module_says_what_needs_it() {
        let mut picker = test_picker(BTreeSet::new());
        picker.desired = picker.manifest.core_ids();
        picker.desired.insert("shader-canvas".to_string());
        picker.desired.insert("wgpu".to_string());
        focus(&mut picker, "wgpu");
        press(&mut picker, KeyCode::Char(' '), KeyModifiers::NONE);
        let screen = screen(&picker, 80);
        assert!(screen.contains("> [+] WGPU"), "{screen}");
        assert!(
            screen.contains("WGPU stays in: needed by Shader Canvas."),
            "{screen}"
        );
    }

    #[test]
    fn enter_applies_only_a_selection_that_resolves() {
        let mut picker = test_picker(BTreeSet::from(["ghost".to_string()]));
        assert_eq!(press(&mut picker, KeyCode::Enter, KeyModifiers::NONE), None);
        picker.desired = picker.manifest.core_ids();
        assert_eq!(
            press(&mut picker, KeyCode::Enter, KeyModifiers::NONE),
            Some(Outcome::Apply {
                modules: picker.desired.clone(),
                project: None,
            })
        );
    }

    #[test]
    fn quit_keys_quit_and_other_modified_keys_do_nothing() {
        let mut picker = test_picker(BTreeSet::new());
        for (code, modifiers) in [
            (KeyCode::Char('q'), KeyModifiers::NONE),
            (KeyCode::Char('Q'), KeyModifiers::SHIFT),
            (KeyCode::Esc, KeyModifiers::NONE),
            (KeyCode::Char('c'), KeyModifiers::CONTROL),
        ] {
            assert_eq!(press(&mut picker, code, modifiers), Some(Outcome::Quit));
        }
        for (code, modifiers) in [
            (KeyCode::Down, KeyModifiers::CONTROL),
            (KeyCode::Enter, KeyModifiers::SHIFT),
            (KeyCode::Char('q'), KeyModifiers::ALT),
            (KeyCode::Char('c'), KeyModifiers::NONE),
        ] {
            assert_eq!(press(&mut picker, code, modifiers), None);
        }
        assert_eq!(picker.cursor, 0);
    }

    #[test]
    fn renders_requested_automatic_and_always_included_modules() {
        let mut picker = test_picker(BTreeSet::new());
        picker.desired = picker.manifest.core_ids();
        picker.desired.insert("sign-in".to_string());
        let screen = screen(&picker, 80);
        assert!(screen.contains("[✓] Sign In"), "{screen}");
        assert!(screen.contains("[+] Social auth providers"), "{screen}");
        assert!(screen.contains("needed by Sign In"), "{screen}");
        assert!(screen.contains("Always included: "), "{screen}");
    }

    #[test]
    fn render_surfaces_resolution_errors() {
        let mut picker = test_picker(BTreeSet::new());
        picker.desired.insert("ghost".to_string());
        let screen = screen(&picker, 24);
        assert!(screen.contains("error: unknown module ghost"), "{screen}");
        assert!(screen.contains("Change the selection to continue."));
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
        let mut picker = test_picker(BTreeSet::new());
        let last = picker.rows.len() - 1;
        picker.cursor = last;
        move_cursor_down(&mut picker);
        assert_eq!(picker.cursor, 0);
        move_cursor_up(&mut picker);
        assert_eq!(picker.cursor, last);
        picker.rows.clear();
        picker.cursor = 0;
        move_cursor_down(&mut picker);
        move_cursor_up(&mut picker);
        assert_eq!(picker.cursor, 0);
    }

    #[test]
    fn render_fills_the_terminal_and_keeps_the_focused_row_visible() {
        for height in 0..=60 {
            let mut picker = test_picker(BTreeSet::new());
            for cursor in 0..picker.rows.len() {
                picker.cursor = cursor;
                let lines = view(&picker, 80, height);
                assert_eq!(lines.len(), height);
                if height >= 3 {
                    let screen = screen(&picker, height);
                    let label = &picker.rows[cursor].label;
                    assert!(screen.contains(&format!("> [ ] {label}")), "{screen}");
                }
            }
        }
    }

    #[test]
    fn mouse_clicks_toggle_rows_and_select_presets() {
        let mut picker = test_picker(BTreeSet::new());
        picker.desired = picker.manifest.core_ids();
        let (_, map) = view_with_map(&picker, 88, 36);
        let preset_row = map.preset_row.unwrap() as u16;
        let (_, full_start, _) = *map.presets.iter().find(|(id, _, _)| *id == "full").unwrap();
        handle_mouse(
            &mut picker,
            &MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column: full_start as u16,
                row: preset_row,
                modifiers: KeyModifiers::NONE,
            },
            &map,
        );
        assert_eq!(picker.preset, "full");
        assert!(picker.desired.len() > picker.manifest.core_ids().len());

        let (offset, row_index) = map
            .row_at_body_offset
            .iter()
            .enumerate()
            .find_map(|(off, item)| item.map(|idx| (off, idx)))
            .unwrap();
        let row_id = picker.rows[row_index].id.clone();
        let was_selected = picker.desired.contains(&row_id);
        handle_mouse(
            &mut picker,
            &MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column: 6,
                row: (map.body_start + offset) as u16,
                modifiers: KeyModifiers::NONE,
            },
            &map,
        );
        assert_eq!(picker.cursor, row_index);
        assert_eq!(picker.desired.contains(&row_id), !was_selected);
    }

    #[test]
    fn number_keys_switch_presets() {
        let mut picker = test_picker(BTreeSet::new());
        press(&mut picker, KeyCode::Char('1'), KeyModifiers::NONE);
        assert_eq!(picker.preset, "minimal");
        let minimal_len = picker.desired.len();
        press(&mut picker, KeyCode::Char('2'), KeyModifiers::NONE);
        assert_eq!(picker.preset, "standard");
        assert!(picker.desired.len() > minimal_len);
        press(&mut picker, KeyCode::Char('3'), KeyModifiers::NONE);
        assert_eq!(picker.preset, "full");
    }

    fn key(code: KeyCode) -> Event {
        Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    fn mouse(kind: MouseEventKind, column: usize, row: usize) -> Event {
        Event::Mouse(MouseEvent {
            kind,
            column: column as u16,
            row: row as u16,
            modifiers: KeyModifiers::NONE,
        })
    }

    fn frames_drawn(picker: &mut Picker, script: Vec<Option<Event>>) -> usize {
        let mut script = script.into_iter();
        let mut frames = 0;
        event_loop(
            picker,
            |_| Ok(script.next().unwrap_or_else(|| Some(key(KeyCode::Esc)))),
            |picker| {
                frames += 1;
                Ok(view_with_map(picker, 88, 36).1)
            },
            || None,
        )
        .unwrap();
        frames
    }

    fn apart(events: impl IntoIterator<Item = Event>) -> Vec<Option<Event>> {
        events
            .into_iter()
            .flat_map(|event| [Some(event), None])
            .collect()
    }

    fn together(events: impl IntoIterator<Item = Event>) -> Vec<Option<Event>> {
        events.into_iter().map(Some).chain([None]).collect()
    }

    #[test]
    fn motion_and_key_releases_draw_nothing() {
        let mut picker = test_picker(BTreeSet::new());
        let motion = (0..100).map(|column| mouse(MouseEventKind::Moved, column, 5));
        let release = Event::Key(KeyEvent::new_with_kind(
            KeyCode::Down,
            KeyModifiers::NONE,
            KeyEventKind::Release,
        ));
        let ignored = motion.chain([release, mouse(MouseEventKind::Up(MouseButton::Left), 1, 1)]);
        assert_eq!(frames_drawn(&mut picker, apart(ignored)), 1);
        assert_eq!(picker.cursor, 0);
        let resized = apart([Event::Resize(88, 36)]);
        assert_eq!(frames_drawn(&mut picker, resized), 2);
    }

    #[test]
    fn waiting_events_end_in_the_same_state_and_draw_once() {
        let events = || {
            let codes = [KeyCode::Char('1'), KeyCode::Down, KeyCode::Char(' ')];
            codes.into_iter().cycle().take(30).map(key)
        };
        let mut one_by_one = test_picker(BTreeSet::new());
        let mut batched = test_picker(BTreeSet::new());
        assert_eq!(frames_drawn(&mut one_by_one, apart(events())), 31);
        assert_eq!(frames_drawn(&mut batched, together(events())), 1 + 1);
        assert_eq!(batched.cursor, one_by_one.cursor);
        assert_eq!(batched.desired, one_by_one.desired);
        assert_eq!(batched.preset, one_by_one.preset);
    }

    #[test]
    fn a_click_after_an_undrawn_change_uses_a_fresh_map() {
        let mut picker = test_picker(BTreeSet::new());
        let (_, stale) = view_with_map(&picker, 88, 36);
        picker.cursor = 30;
        let (_, fresh) = view_with_map(&picker, 88, 36);
        picker.cursor = 0;
        let (offset, row) = fresh
            .row_at_body_offset
            .iter()
            .enumerate()
            .find_map(|(offset, row)| {
                row.filter(|_| stale.row_at_body_offset[offset] != *row)
                    .map(|row| (offset, row))
            })
            .unwrap();
        let click = mouse(
            MouseEventKind::Down(MouseButton::Left),
            6,
            fresh.body_start + offset,
        );
        let moves = (0..30).map(|_| key(KeyCode::Down));
        frames_drawn(&mut picker, together(moves.chain([click])));
        assert_eq!(picker.cursor, row);
        assert!(picker.desired.contains(&picker.rows[row].id));
    }

    #[test]
    fn input_that_never_pauses_still_draws_and_can_be_interrupted() {
        let mut picker = test_picker(BTreeSet::new());
        let mut frames = 0;
        let mut turns = 0;
        event_loop(
            &mut picker,
            |_| Ok(Some(key(KeyCode::Down))),
            |picker| {
                frames += 1;
                Ok(view_with_map(picker, 88, 36).1)
            },
            || {
                turns += 1;
                (turns > 10 * MAX_UNDRAWN_EVENTS).then_some(LoopOutcome::Finished(Outcome::Quit))
            },
        )
        .unwrap();
        assert_eq!(frames, 10);
    }

    #[cfg(unix)]
    #[test]
    fn record_signal_keeps_first_arrival() {
        let pending = std::sync::atomic::AtomicI32::new(-1);
        record_signal(&pending, 2);
        record_signal(&pending, 15);
        assert_eq!(pending.load(Ordering::SeqCst), 2);
    }
}
