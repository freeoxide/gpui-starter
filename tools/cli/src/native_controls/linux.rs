use std::cell::Cell;
use std::rc::Rc;

use nsh_core::JsonValue;
use nsh_platform_linux::gtk4 as gtk;
use nsh_platform_linux::gtk4::prelude::*;
use nsh_platform_linux::{ComponentContext, Components, FocusDirection, NativeComponent};

use super::{NATIVE_BUTTON, NATIVE_CHECKBOX, NATIVE_SEGMENTED, NATIVE_TEXT_FIELD};

fn str_val(value: Option<&JsonValue>) -> String {
    value
        .and_then(JsonValue::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn bool_val(value: Option<&JsonValue>) -> bool {
    value.and_then(JsonValue::as_bool).unwrap_or(false)
}

struct Button {
    widget: gtk::Button,
    context: ComponentContext,
}

impl Button {
    fn create(context: ComponentContext) -> Box<dyn NativeComponent> {
        let widget = gtk::Button::new();
        let emit_ctx = context.clone();
        widget.connect_clicked(move |_| {
            emit_ctx.emit("press", JsonValue::Null);
        });
        Box::new(Self { widget, context })
    }

    fn update_size(&self) {
        let (_, natural, _, _) = self.widget.measure(gtk::Orientation::Horizontal, -1);
        let (_, height, _, _) = self.widget.measure(gtk::Orientation::Vertical, -1);
        self.context.set_size(natural as f32, height as f32);
    }
}

impl NativeComponent for Button {
    fn widget(&self) -> gtk::Widget {
        self.widget.clone().upcast()
    }

    fn focus(&mut self, _direction: FocusDirection) -> bool {
        self.widget.grab_focus()
    }

    fn set_prop(&mut self, name: &str, value: Option<&JsonValue>) {
        match name {
            "title" => {
                self.widget.set_label(&str_val(value));
                self.update_size();
            }
            "primary" => {
                if bool_val(value) {
                    self.widget.add_css_class("suggested-action");
                } else {
                    self.widget.remove_css_class("suggested-action");
                }
            }
            "disabled" => self.widget.set_sensitive(!bool_val(value)),
            _ => {}
        }
    }
}

struct Checkbox {
    widget: gtk::CheckButton,
    guard: Rc<Cell<bool>>,
    context: ComponentContext,
}

impl Checkbox {
    fn create(context: ComponentContext) -> Box<dyn NativeComponent> {
        let widget = gtk::CheckButton::new();
        let guard = Rc::new(Cell::new(false));
        let emit_guard = guard.clone();
        let emit_ctx = context.clone();
        widget.connect_toggled(move |btn| {
            if !emit_guard.get() {
                emit_ctx.emit("change", serde_json::json!({ "checked": btn.is_active() }));
            }
        });
        Box::new(Self {
            widget,
            guard,
            context,
        })
    }

    fn update_size(&self) {
        let (_, natural, _, _) = self.widget.measure(gtk::Orientation::Horizontal, -1);
        let (_, height, _, _) = self.widget.measure(gtk::Orientation::Vertical, -1);
        self.context.set_size(natural as f32, height as f32);
    }
}

impl NativeComponent for Checkbox {
    fn widget(&self) -> gtk::Widget {
        self.widget.clone().upcast()
    }

    fn focus(&mut self, _direction: FocusDirection) -> bool {
        self.widget.grab_focus()
    }

    fn set_prop(&mut self, name: &str, value: Option<&JsonValue>) {
        match name {
            "title" => {
                self.widget.set_label(Some(&str_val(value)));
                self.update_size();
            }
            "checked" => {
                self.guard.set(true);
                self.widget.set_active(bool_val(value));
                self.guard.set(false);
            }
            "disabled" => self.widget.set_sensitive(!bool_val(value)),
            _ => {}
        }
    }
}

struct Segmented {
    container: gtk::Box,
    buttons: Vec<gtk::ToggleButton>,
    items: Vec<String>,
    selected: i32,
    guard: Rc<Cell<bool>>,
    context: ComponentContext,
}

impl Segmented {
    fn create(context: ComponentContext) -> Box<dyn NativeComponent> {
        let container = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        container.add_css_class("linked");
        container.set_homogeneous(true);
        Box::new(Self {
            container,
            buttons: Vec::new(),
            items: Vec::new(),
            selected: -1,
            guard: Rc::new(Cell::new(false)),
            context,
        })
    }

    fn rebuild(&mut self) {
        while let Some(child) = self.container.first_child() {
            self.container.remove(&child);
        }
        self.buttons.clear();
        let mut first: Option<gtk::ToggleButton> = None;
        for (index, label) in self.items.iter().enumerate() {
            let btn = gtk::ToggleButton::with_label(label);
            btn.set_hexpand(true);
            if let Some(group) = &first {
                btn.set_group(Some(group));
            } else {
                first = Some(btn.clone());
            }
            let emit_guard = self.guard.clone();
            let emit_ctx = self.context.clone();
            btn.connect_toggled(move |toggle| {
                if !emit_guard.get() && toggle.is_active() {
                    emit_ctx.emit("change", serde_json::json!({ "index": index as i32 }));
                }
            });
            self.container.append(&btn);
            self.buttons.push(btn);
        }
        self.sync_selected();
        let (_, height, _, _) = self.container.measure(gtk::Orientation::Vertical, -1);
        self.context.set_size(0.0, height.max(32) as f32);
    }

    fn sync_selected(&self) {
        self.guard.set(true);
        for (index, btn) in self.buttons.iter().enumerate() {
            btn.set_active(index as i32 == self.selected);
        }
        self.guard.set(false);
    }
}

impl NativeComponent for Segmented {
    fn widget(&self) -> gtk::Widget {
        self.container.clone().upcast()
    }

    fn focus(&mut self, direction: FocusDirection) -> bool {
        let target = match direction {
            FocusDirection::Backward => self.buttons.last(),
            _ => self
                .buttons
                .get(self.selected.max(0) as usize)
                .or_else(|| self.buttons.first()),
        };
        target.is_some_and(|btn| btn.grab_focus())
    }

    fn set_prop(&mut self, name: &str, value: Option<&JsonValue>) {
        match name {
            "items" => {
                let next: Vec<String> = value
                    .and_then(JsonValue::as_array)
                    .map(|arr| {
                        arr.iter()
                            .filter_map(JsonValue::as_str)
                            .map(str::to_owned)
                            .collect()
                    })
                    .unwrap_or_default();
                if next != self.items {
                    self.items = next;
                    self.rebuild();
                }
            }
            "selected" => {
                self.selected = value.and_then(JsonValue::as_i64).unwrap_or(-1) as i32;
                self.sync_selected();
            }
            "disabled" => self.container.set_sensitive(!bool_val(value)),
            _ => {}
        }
    }
}

struct TextField {
    widget: gtk::Entry,
    guard: Rc<Cell<bool>>,
}

impl TextField {
    fn create(context: ComponentContext) -> Box<dyn NativeComponent> {
        let widget = gtk::Entry::new();
        widget.set_hexpand(true);
        let guard = Rc::new(Cell::new(false));
        let emit_guard = guard.clone();
        let emit_ctx = context.clone();
        widget.connect_changed(move |entry| {
            if !emit_guard.get() {
                emit_ctx.emit(
                    "change",
                    serde_json::json!({ "text": entry.text().to_string() }),
                );
            }
        });
        let focus = gtk::EventControllerFocus::new();
        let blur_ctx = context.clone();
        focus.connect_leave(move |_| {
            blur_ctx.emit("blur", JsonValue::Null);
        });
        widget.add_controller(focus);
        let (_, height, _, _) = widget.measure(gtk::Orientation::Vertical, -1);
        context.set_size(0.0, height.max(32) as f32);
        Box::new(Self { widget, guard })
    }
}

impl NativeComponent for TextField {
    fn widget(&self) -> gtk::Widget {
        self.widget.clone().upcast()
    }

    fn focus(&mut self, _direction: FocusDirection) -> bool {
        self.widget.grab_focus()
    }

    fn set_prop(&mut self, name: &str, value: Option<&JsonValue>) {
        match name {
            "text" => {
                let text = str_val(value);
                if self.widget.text().as_str() != text {
                    self.guard.set(true);
                    self.widget.set_text(&text);
                    self.guard.set(false);
                }
            }
            "placeholder" => self.widget.set_placeholder_text(Some(&str_val(value))),
            "disabled" => self.widget.set_sensitive(!bool_val(value)),
            _ => {}
        }
    }
}

pub(super) fn register(components: &Components) {
    components.register(NATIVE_BUTTON, Rc::new(Button::create));
    components.register(NATIVE_CHECKBOX, Rc::new(Checkbox::create));
    components.register(NATIVE_SEGMENTED, Rc::new(Segmented::create));
    components.register(NATIVE_TEXT_FIELD, Rc::new(TextField::create));
}
