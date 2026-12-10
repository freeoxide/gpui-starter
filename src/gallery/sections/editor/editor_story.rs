//! Editor section, ported from the upstream `EditorStory`: a tabbed code
//! editor with font controls plus the text and range decoration collections.

use std::{ops::Range, rc::Rc};

use gpui_kit::component::{
    ActiveTheme as _,
    button::{Button, DropdownButton},
    h_flex,
    input::{
        Editor, EditorState, InlayHintProvider, RangeDecoration, RangeDecorationCollection,
        RangeDecorationStyle, Rope, TabSize, TextDecoration, TextDecorationCollection,
    },
    menu::PopupMenuItem,
    tab::TabBar,
    v_flex,
};
use gpui_kit::{prelude::FluentBuilder as _, *};

use crate::gallery::demo::section;
use crate::gallery::registry::GallerySection;

const EXAMPLE_CODE: &str = include_str!("fixtures/editor_preview.rs");

const INLAY_CODE: &str = r#"let count = 42;
let name = "gpui";
let ready = true;
"#;

const DECORATION_TEXT: &str = "Decoration styles\nColor highlights important text.\nItalic adds emphasis.\nUnderline marks review text.\n\nFill: marks a tracked range.\n\nFrame: outlines a tracked range.";

/// Type hints for `let` bindings, inferred from the literal on the right.
struct RustInlayHints;

/// One hint per `let <name> =` line: the byte offset just after the name
/// and a type label guessed from the literal that follows `=`.
fn rust_inlay_hints(text: &str) -> Vec<(usize, &'static str)> {
    let mut hints = Vec::new();
    let mut line_start = 0usize;
    for chunk in text.split_inclusive('\n') {
        let line = chunk.trim_end_matches(['\n', '\r']);
        line_start += chunk.len();
        let trimmed = line.trim_start();
        let Some(rest) = trimmed.strip_prefix("let ") else {
            continue;
        };
        let rest = rest.strip_prefix("mut ").unwrap_or(rest);
        let Some(name_end) = rest.find(|ch: char| !(ch.is_alphanumeric() || ch == '_')) else {
            continue;
        };
        if name_end == 0 {
            continue;
        }
        let after_name = &rest[name_end..];
        let Some(eq) = after_name.find('=') else {
            continue;
        };
        // A typed binding already carries its type, so it gets no hint.
        if !after_name[..eq].trim().is_empty() {
            continue;
        }
        let value = after_name[eq + 1..].trim_start();
        let label = if value.starts_with('"') {
            ": &str"
        } else if value.starts_with("true") || value.starts_with("false") {
            ": bool"
        } else if value
            .chars()
            .next()
            .is_some_and(|ch| ch.is_ascii_digit() || ch == '-')
        {
            ": i32"
        } else {
            ": _"
        };
        let name_offset = line_start - chunk.len() + (line.len() - rest.len()) + name_end;
        hints.push((name_offset, label));
    }
    hints
}

/// Convert a byte offset to an LSP position (UTF-16 columns) by scanning.
fn offset_to_position(text: &str, offset: usize) -> lsp_types::Position {
    let mut position = lsp_types::Position {
        line: 0,
        character: 0,
    };
    for ch in text[..offset.min(text.len())].chars() {
        if ch == '\n' {
            position.line += 1;
            position.character = 0;
        } else {
            position.character += ch.len_utf16() as u32;
        }
    }
    position
}

impl InlayHintProvider for RustInlayHints {
    fn inlay_hints(
        &self,
        text: &Rope,
        range: Range<usize>,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Task<anyhow::Result<Vec<lsp_types::InlayHint>>> {
        let full = text.slice(0..text.len()).to_string();
        let hints = rust_inlay_hints(&full)
            .into_iter()
            .filter(|(offset, _)| range.contains(offset))
            .map(|(offset, label)| lsp_types::InlayHint {
                position: offset_to_position(&full, offset),
                label: lsp_types::InlayHintLabel::String(label.into()),
                kind: Some(lsp_types::InlayHintKind::TYPE),
                text_edits: None,
                tooltip: None,
                padding_left: Some(true),
                padding_right: None,
                data: None,
            })
            .collect();
        Task::ready(Ok(hints))
    }
}

pub struct EditorSection {
    editor_state: Entity<EditorState>,
    decorations_state: Entity<EditorState>,
    inlay_state: Entity<EditorState>,
    _decorations: TextDecorationCollection,
    _range_decorations: RangeDecorationCollection,
    active_tab: usize,
    readonly: bool,
    font_family: Option<SharedString>,
    font_size: Pixels,
}

impl EditorSection {
    pub fn view(window: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self::new(window, cx))
    }

    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let editor_state = cx.new(|cx| {
            EditorState::new(window, cx)
                .language("rust")
                .folding(true)
                .tab_size(TabSize {
                    tab_size: 4,
                    ..Default::default()
                })
                .default_value(EXAMPLE_CODE)
        });

        let decorations_state = cx.new(|cx| {
            EditorState::new(window, cx)
                .language("text")
                .default_value(DECORATION_TEXT)
        });

        let inlay_state = cx.new(|cx| {
            EditorState::new(window, cx)
                .language("rust")
                .default_value(INLAY_CODE)
        });
        inlay_state.update(cx, |state, cx| {
            state.lsp_mut().inlay_hint_provider = Some(Rc::new(RustInlayHints));
            state.refresh(cx);
        });

        let marker = "Decoration styles";
        let color_range = "Color";
        let italic_range = "Italic";
        let underline_range = "Underline";
        let fill_range = "marks a tracked range.";
        let frame_range = "outlines a tracked range.";
        // A silent fallback to byte 0 would highlight the wrong ranges.
        let find_start = |needle: &str| {
            DECORATION_TEXT
                .find(needle)
                .expect("marker present in DECORATION_TEXT")
        };
        let marker_start = find_start(marker);
        let color_start = find_start(color_range);
        let italic_start = find_start(italic_range);
        let underline_start = find_start(underline_range);
        let fill_start = find_start(fill_range);
        let frame_start = find_start(frame_range);
        let decorations = decorations_state.update(cx, |state, cx| {
            state.create_decorations_collection(
                vec![
                    TextDecoration::new(
                        marker_start..marker_start + marker.len(),
                        HighlightStyle {
                            background_color: Some(cx.theme().warning.opacity(0.2)),
                            font_weight: Some(FontWeight::BOLD),
                            color: Some(cx.theme().danger),
                            ..Default::default()
                        },
                    ),
                    TextDecoration::new(
                        color_start..color_start + color_range.len(),
                        HighlightStyle {
                            color: Some(cx.theme().success),
                            font_weight: Some(FontWeight::BOLD),
                            font_style: Some(FontStyle::Italic),
                            ..Default::default()
                        },
                    ),
                    TextDecoration::new(
                        italic_start..italic_start + italic_range.len(),
                        HighlightStyle {
                            color: Some(cx.theme().info),
                            font_style: Some(FontStyle::Italic),
                            ..Default::default()
                        },
                    ),
                    TextDecoration::new(
                        underline_start..underline_start + underline_range.len(),
                        HighlightStyle {
                            underline: Some(UnderlineStyle {
                                color: Some(cx.theme().warning),
                                thickness: px(2.),
                                wavy: true,
                            }),
                            ..Default::default()
                        },
                    ),
                ],
                cx,
            )
        });

        // Geometry is a separate owner from text styling. Both follow edits,
        // including newlines inserted before these ranges.
        let range_decorations = decorations_state.update(cx, |state, cx| {
            state.create_range_decorations_collection(
                vec![
                    RangeDecoration::new(fill_start..fill_start + fill_range.len())
                        .with_style(RangeDecorationStyle::Fill),
                    RangeDecoration::new(frame_start..frame_start + frame_range.len()),
                ],
                cx,
            )
        });

        Self {
            editor_state,
            decorations_state,
            inlay_state,
            _decorations: decorations,
            _range_decorations: range_decorations,
            active_tab: 0,
            readonly: false,
            font_family: None,
            font_size: cx.theme().mono_font_size,
        }
    }

    /// The font families to offer beside the theme's own monospace one.
    const FONT_FAMILIES: [&'static str; 3] = ["Menlo", "Consolas", "Monaco"];

    /// The font sizes to switch the editor between.
    const FONT_SIZES: [Pixels; 4] = [px(11.), px(13.), px(16.), px(20.)];

    fn render_toolbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let story = cx.entity();
        let readonly = self.readonly;
        let family = self.font_family.clone();
        let size = self.font_size;

        DropdownButton::new("editor-options")
            .button(Button::new("editor-options-trigger").label("Options"))
            .dropdown_menu(move |menu, window, _| {
                let menu = menu.item(PopupMenuItem::new("Readonly").checked(readonly).on_click(
                    window.listener_for(&story, |this, _, _, cx| {
                        this.readonly = !this.readonly;
                        cx.notify();
                    }),
                ));

                let menu = std::iter::once(None)
                    .chain(Self::FONT_FAMILIES.map(|name| Some(SharedString::from(name))))
                    .fold(menu.separator().label("Font family"), |menu, item| {
                        let label = item.clone().unwrap_or_else(|| "Theme default".into());

                        menu.item(PopupMenuItem::new(label).checked(family == item).on_click(
                            window.listener_for(&story, move |this, _, _, cx| {
                                this.font_family = item.clone();
                                cx.notify();
                            }),
                        ))
                    });

                Self::FONT_SIZES
                    .iter()
                    .fold(menu.separator().label("Font size"), |menu, &item| {
                        menu.item(
                            PopupMenuItem::new(item.to_string())
                                .checked(size == item)
                                .on_click(window.listener_for(&story, move |this, _, _, cx| {
                                    this.font_size = item;
                                    cx.notify();
                                })),
                        )
                    })
            })
    }
}

impl Render for EditorSection {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .w_full()
            .gap_3()
            .p_4()
            .child(
                h_flex()
                    .justify_between()
                    .child(
                        TabBar::new("editor-story-tabs")
                            .w_64()
                            .underline()
                            .selected_index(self.active_tab)
                            .on_click(cx.listener(|this, selected: &usize, _, cx| {
                                this.active_tab = *selected;
                                cx.notify();
                            }))
                            .child("Code")
                            .child("Decorations"),
                    )
                    .child(self.render_toolbar(cx)),
            )
            // Native builds highlight via tree-sitter; wasm carries the subset
            // listed in Cargo.toml. Gutter and font controls work either way.
            .child(div().min_h_0().h(rems(30.)).child(if self.active_tab == 0 {
                Editor::new(&self.editor_state)
                    .when_some(self.font_family.clone(), |this, family| {
                        this.font_family(family)
                    })
                    .text_size(self.font_size)
                    .readonly(self.readonly)
                    .size_full()
                    .into_any_element()
            } else {
                Editor::new(&self.decorations_state)
                    .when_some(self.font_family.clone(), |this, family| {
                        this.font_family(family)
                    })
                    .text_size(self.font_size)
                    .readonly(self.readonly)
                    .size_full()
                    .into_any_element()
            }))
            .child(
                section("editor-inlay-hints", "Inlay hints")
                    .description(
                        "A provider returns type hints for each let binding, drawn after the variable name.",
                    )
                    .child(
                        div()
                            .w(rems(40.))
                            .h(rems(10.))
                            .border_1()
                            .border_color(cx.theme().border)
                            .rounded(cx.theme().radius)
                            .overflow_hidden()
                            .child(
                                Editor::new(&self.inlay_state)
                                    .when_some(self.font_family.clone(), |this, family| {
                                        this.font_family(family)
                                    })
                                    .text_size(self.font_size)
                                    .readonly(self.readonly)
                                    .size_full(),
                            ),
                    ),
            )
    }
}

pub fn register(sections: &mut Vec<GallerySection>, window: &mut Window, cx: &mut App) {
    sections.push(GallerySection::new(
        "editor",
        "Editor",
        "A code editor with gutter, readonly state, and font controls, plus a decorations tab showing styled text ranges and tracked fill and frame ranges. Syntax highlighting and folding come from the crate's tree-sitter grammars (a wasm-capable subset on wasm), and type labels come from an inlay hint provider.",
        EditorSection::view(window, cx),
    ));
}

#[cfg(test)]
mod tests {
    use super::rust_inlay_hints;

    #[test]
    fn rust_inlay_hints_labels_let_bindings() {
        let snippet = "fn main() {\n    let count = 42;\n    println!(\"{count}\");\n    let name = \"gpui\";\n}\n";
        let hints = rust_inlay_hints(snippet);

        assert_eq!(hints.len(), 2);
        assert_eq!(hints[0].1, ": i32");
        assert_eq!(hints[1].1, ": &str");
        // Each offset sits just after the variable name, before the " =".
        assert!(snippet[hints[0].0..].starts_with(" ="));
        assert!(snippet[hints[1].0..].starts_with(" ="));
    }

    #[test]
    fn rust_inlay_hints_skips_non_let_lines() {
        let snippet = "let total: i32 = 1;\ncount = 42;\nletx = 1;\n";

        assert!(rust_inlay_hints(snippet).is_empty());
    }
}
