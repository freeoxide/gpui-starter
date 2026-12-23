use std::cell::Cell;
use std::rc::Rc;

use nsh_core::JsonValue;
use nsh_platform_windows::windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use nsh_platform_windows::windows::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, SetFocus};
use nsh_platform_windows::windows::Win32::UI::Shell::{
    DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass,
};
use nsh_platform_windows::windows::Win32::UI::WindowsAndMessaging::{
    BM_GETCHECK, BM_SETCHECK, BS_AUTOCHECKBOX, BS_AUTORADIOBUTTON, BS_DEFPUSHBUTTON, BS_PUSHBUTTON,
    CreateWindowExW, DestroyWindow, GetWindowTextLengthW, GetWindowTextW, HMENU, SendMessageW,
    SetWindowTextW, WINDOW_EX_STYLE, WINDOW_STYLE, WM_COMMAND, WS_CHILD, WS_TABSTOP, WS_VISIBLE,
};
use nsh_platform_windows::windows::core::{PCWSTR, w};
use nsh_platform_windows::{ComponentContext, Components, FocusDirection, NativeComponent};

use super::{NATIVE_BUTTON, NATIVE_CHECKBOX, NATIVE_SEGMENTED, NATIVE_TEXT_FIELD};

const BM_SETSTYLE: u32 = 0x00F4;
const EM_SETCUEBANNER: u32 = 0x1501;
const BN_CLICKED: u16 = 0;
const EN_CHANGE: u16 = 0x0300;
const EN_KILLFOCUS: u16 = 0x0200;
const BST_CHECKED: usize = 1;
const BST_UNCHECKED: usize = 0;
const ES_AUTOHSCROLL: u32 = 0x0080;
const WS_BORDER: u32 = 0x0080_0000;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn read_text(hwnd: HWND) -> String {
    // SAFETY: hwnd is a valid window owned by this component.
    unsafe {
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; (len + 1) as usize];
        let copied = GetWindowTextW(hwnd, &mut buf);
        String::from_utf16_lossy(&buf[..copied as usize])
    }
}

fn str_val(value: Option<&JsonValue>) -> String {
    value
        .and_then(JsonValue::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn bool_val(value: Option<&JsonValue>) -> bool {
    value.and_then(JsonValue::as_bool).unwrap_or(false)
}

unsafe extern "system" fn command_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    data: usize,
) -> LRESULT {
    // SAFETY: `data` points to a boxed Hook that lives until the host window is destroyed.
    unsafe {
        if msg == WM_COMMAND {
            let code = ((wparam.0 >> 16) & 0xffff) as u16;
            let hook = &*(data as *const Hook);
            if !hook.guard.get() {
                match (hook.kind, code) {
                    (Kind::Button, BN_CLICKED) => {
                        hook.context.emit("press", JsonValue::Null);
                    }
                    (Kind::Checkbox, BN_CLICKED) => {
                        let checked = SendMessageW(
                            HWND(lparam.0 as _),
                            BM_GETCHECK,
                            Some(WPARAM(0)),
                            Some(LPARAM(0)),
                        )
                        .0 as usize
                            == BST_CHECKED;
                        hook.context
                            .emit("change", serde_json::json!({ "checked": checked }));
                    }
                    (Kind::Segmented, BN_CLICKED) => {
                        let index = (wparam.0 & 0xffff) as i32;
                        hook.context
                            .emit("change", serde_json::json!({ "index": index }));
                    }
                    (Kind::TextField, EN_CHANGE) => {
                        let text = read_text(HWND(lparam.0 as _));
                        hook.context
                            .emit("change", serde_json::json!({ "text": text }));
                    }
                    (Kind::TextField, EN_KILLFOCUS) => {
                        hook.context.emit("blur", JsonValue::Null);
                    }
                    _ => {}
                }
            }
        }
        DefSubclassProc(hwnd, msg, wparam, lparam)
    }
}

#[derive(Clone, Copy)]
enum Kind {
    Button,
    Checkbox,
    Segmented,
    TextField,
}

struct Hook {
    kind: Kind,
    guard: Rc<Cell<bool>>,
    context: ComponentContext,
}

struct WinControl {
    hwnd: HWND,
    children: Vec<HWND>,
    hook: *mut Hook,
    guard: Rc<Cell<bool>>,
    context: ComponentContext,
    kind: Kind,
}

impl WinControl {
    fn create(kind: Kind, context: ComponentContext) -> Box<dyn NativeComponent> {
        let guard = Rc::new(Cell::new(false));
        // SAFETY: creating a child host container HWND and subclassing it to receive WM_COMMAND from its control.
        let (hwnd, children, hook) = unsafe {
            let host = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                PCWSTR::null(),
                WS_CHILD | WS_VISIBLE,
                0,
                0,
                160,
                28,
                None,
                None,
                None,
                None,
            )
            .unwrap_or_default();
            let hook = Box::into_raw(Box::new(Hook {
                kind,
                guard: guard.clone(),
                context: context.clone(),
            }));
            let _ = SetWindowSubclass(host, Some(command_proc), 1, hook as usize);
            let children = match kind {
                Kind::Button => vec![
                    CreateWindowExW(
                        WINDOW_EX_STYLE(0),
                        w!("BUTTON"),
                        w!(""),
                        WINDOW_STYLE(
                            WS_CHILD.0 | WS_VISIBLE.0 | WS_TABSTOP.0 | BS_PUSHBUTTON as u32,
                        ),
                        0,
                        0,
                        120,
                        28,
                        Some(host),
                        None,
                        None,
                        None,
                    )
                    .unwrap_or_default(),
                ],
                Kind::Checkbox => vec![
                    CreateWindowExW(
                        WINDOW_EX_STYLE(0),
                        w!("BUTTON"),
                        w!(""),
                        WINDOW_STYLE(
                            WS_CHILD.0 | WS_VISIBLE.0 | WS_TABSTOP.0 | BS_AUTOCHECKBOX as u32,
                        ),
                        0,
                        0,
                        160,
                        24,
                        Some(host),
                        None,
                        None,
                        None,
                    )
                    .unwrap_or_default(),
                ],
                Kind::Segmented => Vec::new(),
                Kind::TextField => vec![
                    CreateWindowExW(
                        WINDOW_EX_STYLE(0),
                        w!("EDIT"),
                        w!(""),
                        WINDOW_STYLE(
                            WS_CHILD.0 | WS_VISIBLE.0 | WS_TABSTOP.0 | WS_BORDER | ES_AUTOHSCROLL,
                        ),
                        0,
                        0,
                        200,
                        28,
                        Some(host),
                        None,
                        None,
                        None,
                    )
                    .unwrap_or_default(),
                ],
            };
            (host, children, hook)
        };
        let height = match kind {
            Kind::Checkbox => 24.0,
            _ => 28.0,
        };
        let width = match kind {
            Kind::TextField | Kind::Segmented => 0.0,
            Kind::Button => 110.0,
            Kind::Checkbox => 180.0,
        };
        context.set_size(width, height);
        Box::new(Self {
            hwnd,
            children,
            hook,
            guard,
            context,
            kind,
        })
    }
}

impl Drop for WinControl {
    fn drop(&mut self) {
        // SAFETY: host and children were created by WinControl::new and hook was allocated with Box::into_raw.
        unsafe {
            for child in self.children.drain(..) {
                let _ = DestroyWindow(child);
            }
            let _ = RemoveWindowSubclass(self.hwnd, Some(command_proc), 1);
            let _ = DestroyWindow(self.hwnd);
            if !self.hook.is_null() {
                drop(Box::from_raw(self.hook));
            }
        }
    }
}

impl NativeComponent for WinControl {
    fn window(&self) -> Option<HWND> {
        Some(self.hwnd)
    }

    fn focus(&mut self, direction: FocusDirection) -> bool {
        let target = match (self.kind, direction) {
            (Kind::Segmented, FocusDirection::Backward) => self.children.last(),
            _ => self.children.first(),
        };
        let Some(&child) = target else {
            return false;
        };
        // SAFETY: child HWND belongs to this component and lives until Drop.
        unsafe { SetFocus(Some(child)).is_ok() }
    }

    fn set_prop(&mut self, name: &str, value: Option<&JsonValue>) {
        // SAFETY: child HWNDs are valid for the lifetime of self.
        unsafe {
            match (self.kind, name) {
                (Kind::Button | Kind::Checkbox, "title") => {
                    if let Some(&child) = self.children.first() {
                        let w = wide(&str_val(value));
                        let _ = SetWindowTextW(child, PCWSTR(w.as_ptr()));
                    }
                }
                (Kind::Button, "primary") => {
                    if let Some(&child) = self.children.first() {
                        let style = if bool_val(value) {
                            BS_DEFPUSHBUTTON
                        } else {
                            BS_PUSHBUTTON
                        };
                        let _ = SendMessageW(
                            child,
                            BM_SETSTYLE,
                            Some(WPARAM(style as usize)),
                            Some(LPARAM(1)),
                        );
                    }
                }
                (Kind::Checkbox, "checked") => {
                    if let Some(&child) = self.children.first() {
                        self.guard.set(true);
                        let state = if bool_val(value) {
                            BST_CHECKED
                        } else {
                            BST_UNCHECKED
                        };
                        let _ =
                            SendMessageW(child, BM_SETCHECK, Some(WPARAM(state)), Some(LPARAM(0)));
                        self.guard.set(false);
                    }
                }
                (Kind::Segmented, "items") => {
                    for child in self.children.drain(..) {
                        let _ = DestroyWindow(child);
                    }
                    let items: Vec<String> = value
                        .and_then(JsonValue::as_array)
                        .map(|arr| {
                            arr.iter()
                                .filter_map(JsonValue::as_str)
                                .map(str::to_owned)
                                .collect()
                        })
                        .unwrap_or_default();
                    for (index, label) in items.iter().enumerate() {
                        let w = wide(label);
                        let child = CreateWindowExW(
                            WINDOW_EX_STYLE(0),
                            w!("BUTTON"),
                            PCWSTR(w.as_ptr()),
                            WINDOW_STYLE(
                                WS_CHILD.0
                                    | WS_VISIBLE.0
                                    | WS_TABSTOP.0
                                    | BS_AUTORADIOBUTTON as u32,
                            ),
                            (index as i32) * 90,
                            0,
                            90,
                            24,
                            Some(self.hwnd),
                            Some(HMENU(index as _)),
                            None,
                            None,
                        )
                        .unwrap_or_default();
                        self.children.push(child);
                    }
                    self.context.set_size(0.0, 28.0);
                }
                (Kind::Segmented, "selected") => {
                    let selected = value.and_then(JsonValue::as_i64).unwrap_or(-1) as usize;
                    self.guard.set(true);
                    for (index, &child) in self.children.iter().enumerate() {
                        let state = if index == selected {
                            BST_CHECKED
                        } else {
                            BST_UNCHECKED
                        };
                        let _ =
                            SendMessageW(child, BM_SETCHECK, Some(WPARAM(state)), Some(LPARAM(0)));
                    }
                    self.guard.set(false);
                }
                (Kind::TextField, "text") => {
                    if let Some(&child) = self.children.first() {
                        let text = str_val(value);
                        if read_text(child) != text {
                            self.guard.set(true);
                            let w = wide(&text);
                            let _ = SetWindowTextW(child, PCWSTR(w.as_ptr()));
                            self.guard.set(false);
                        }
                    }
                }
                (Kind::TextField, "placeholder") => {
                    if let Some(&child) = self.children.first() {
                        let w = wide(&str_val(value));
                        let _ = SendMessageW(
                            child,
                            EM_SETCUEBANNER,
                            Some(WPARAM(1)),
                            Some(LPARAM(w.as_ptr() as isize)),
                        );
                    }
                }
                (_, "disabled") => {
                    let enabled = !bool_val(value);
                    for &child in &self.children {
                        let _ = EnableWindow(child, enabled);
                    }
                }
                _ => {}
            }
        }
    }
}

pub(super) fn register(components: &Components) {
    components.register(
        NATIVE_BUTTON,
        Rc::new(|ctx| WinControl::create(Kind::Button, ctx)),
    );
    components.register(
        NATIVE_CHECKBOX,
        Rc::new(|ctx| WinControl::create(Kind::Checkbox, ctx)),
    );
    components.register(
        NATIVE_SEGMENTED,
        Rc::new(|ctx| WinControl::create(Kind::Segmented, ctx)),
    );
    components.register(
        NATIVE_TEXT_FIELD,
        Rc::new(|ctx| WinControl::create(Kind::TextField, ctx)),
    );
}
