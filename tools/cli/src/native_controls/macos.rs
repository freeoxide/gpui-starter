use std::ffi::{CStr, CString, c_char};
use std::rc::Rc;

use nsh_core::JsonValue;
use nsh_platform_macos::{
    ComponentContext, Components, FocusDirection, NativeComponent,
    objc2::{
        DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send,
        rc::Retained,
        runtime::{AnyClass, AnyObject, NSObject, Sel},
        sel,
    },
    objc2_app_kit::NSView,
    objc2_foundation::{NSPoint, NSRect, NSSize},
};

use super::{NATIVE_BUTTON, NATIVE_CHECKBOX, NATIVE_SEGMENTED, NATIVE_TEXT_FIELD};

#[derive(Clone, Copy)]
enum Kind {
    Button,
    Checkbox,
    Segmented,
    TextField,
}

const KINDS: [(&str, Kind); 4] = [
    (NATIVE_BUTTON, Kind::Button),
    (NATIVE_CHECKBOX, Kind::Checkbox),
    (NATIVE_SEGMENTED, Kind::Segmented),
    (NATIVE_TEXT_FIELD, Kind::TextField),
];

fn class(name: &CStr) -> &'static AnyClass {
    AnyClass::get(name).expect("AppKit class")
}

fn ns_string(text: &str) -> Retained<AnyObject> {
    let text = CString::new(text.replace('\0', "")).unwrap_or_default();
    // SAFETY: NSString's documented factory with a NUL-terminated UTF-8 string.
    unsafe { msg_send![class(c"NSString"), stringWithUTF8String: text.as_ptr()] }
}

unsafe fn string_value(control: &AnyObject) -> String {
    // SAFETY: caller ensures `control` responds to `stringValue` and `UTF8String` lives as long as `s`.
    unsafe {
        let s: Option<Retained<AnyObject>> = msg_send![control, stringValue];
        let Some(s) = s else {
            return String::new();
        };
        let p: *const c_char = msg_send![&*s, UTF8String];
        if p.is_null() {
            String::new()
        } else {
            CStr::from_ptr(p).to_string_lossy().into_owned()
        }
    }
}

struct TargetIvars {
    kind: Kind,
    context: ComponentContext,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements; target only forwards actions to ComponentContext.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "GpuiStarterNativeTarget"]
    #[ivars = TargetIvars]
    struct Target;

    impl Target {
        #[unsafe(method(act:))]
        fn act(&self, sender: &AnyObject) {
            let ivars = self.ivars();
            // SAFETY: each selector matches the AppKit control created for `ivars.kind`.
            unsafe {
                match ivars.kind {
                    Kind::Button => ivars.context.emit("press", JsonValue::Null),
                    Kind::Checkbox => {
                        let state: isize = msg_send![sender, state];
                        ivars
                            .context
                            .emit("change", serde_json::json!({ "checked": state == 1 }));
                    }
                    Kind::Segmented => {
                        let index: isize = msg_send![sender, selectedSegment];
                        ivars
                            .context
                            .emit("change", serde_json::json!({ "index": index }));
                    }
                    Kind::TextField => {}
                }
            }
        }

        #[unsafe(method(controlTextDidChange:))]
        fn text_changed(&self, note: &AnyObject) {
            // SAFETY: NSNotification's `object` is the NSTextField whose delegate is this target.
            unsafe {
                let field: Option<Retained<AnyObject>> = msg_send![note, object];
                if let Some(field) = field {
                    let text = string_value(&field);
                    self.ivars()
                        .context
                        .emit("change", serde_json::json!({ "text": text }));
                }
            }
        }

        #[unsafe(method(controlTextDidEndEditing:))]
        fn text_ended(&self, _note: &AnyObject) {
            self.ivars().context.emit("blur", JsonValue::Null);
        }
    }
);

impl Target {
    fn new(mtm: MainThreadMarker, kind: Kind, context: ComponentContext) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(TargetIvars { kind, context });
        // SAFETY: NSObject's designated initializer.
        unsafe { msg_send![super(this), init] }
    }
}

#[derive(Default)]
struct State {
    title: String,
    text: String,
    placeholder: String,
    primary: bool,
    checked: bool,
    disabled: bool,
    selected: isize,
    items: Vec<String>,
}

struct Control {
    kind: Kind,
    view: Retained<NSView>,
    _target: Retained<Target>,
    context: ComponentContext,
    state: State,
}

impl Control {
    fn apply(&self) {
        let view: &AnyObject = &self.view;
        let state = &self.state;
        // SAFETY: each call matches the documented AppKit API for the view created for `self.kind`.
        unsafe {
            let _: () = msg_send![view, setEnabled: !state.disabled];
            match self.kind {
                Kind::Button => {
                    let _: () = msg_send![view, setTitle: &*ns_string(&state.title)];
                    let _: () = msg_send![view, setBezelStyle: 1_usize];
                    let _: () = msg_send![view, setBordered: true];
                    let key = if state.primary { "\r" } else { "" };
                    let _: () = msg_send![view, setKeyEquivalent: &*ns_string(key)];
                }
                Kind::Checkbox => {
                    let _: () = msg_send![view, setTitle: &*ns_string(&state.title)];
                    let _: () = msg_send![view, setState: isize::from(state.checked)];
                }
                Kind::Segmented => {
                    let count: isize = msg_send![view, segmentCount];
                    if count as usize != state.items.len() {
                        let _: () = msg_send![view, setSegmentCount: state.items.len() as isize];
                    }
                    for (at, item) in state.items.iter().enumerate() {
                        let _: () = msg_send![
                            view,
                            setLabel: &*ns_string(item),
                            forSegment: at as isize
                        ];
                    }
                    if state.selected >= 0 && (state.selected as usize) < state.items.len() {
                        let _: () = msg_send![view, setSelectedSegment: state.selected];
                    }
                }
                Kind::TextField => {
                    let _: () =
                        msg_send![view, setPlaceholderString: &*ns_string(&state.placeholder)];
                    if string_value(view) != state.text {
                        let _: () = msg_send![view, setStringValue: &*ns_string(&state.text)];
                    }
                }
            }
            let size: NSSize = msg_send![view, fittingSize];
            let width = match self.kind {
                Kind::TextField | Kind::Segmented => 0.0,
                _ => size.width.max(0.0) as f32,
            };
            self.context.set_size(width, size.height.max(0.0) as f32);
        }
    }
}

impl NativeComponent for Control {
    fn view(&self) -> Retained<NSView> {
        self.view.clone()
    }

    fn focus(&mut self, _direction: FocusDirection) -> bool {
        if self.state.disabled {
            return false;
        }
        // SAFETY: NSView's `window` and NSWindow's `makeFirstResponder:`.
        unsafe {
            let window: Option<Retained<AnyObject>> = msg_send![&*self.view, window];
            if let Some(window) = window {
                let ok: bool = msg_send![&*window, makeFirstResponder: &*self.view];
                return ok;
            }
        }
        false
    }

    fn set_prop(&mut self, name: &str, value: Option<&JsonValue>) {
        let str_val =
            |v: Option<&JsonValue>| v.and_then(JsonValue::as_str).unwrap_or_default().to_owned();
        let bool_val = |v: Option<&JsonValue>| v.and_then(JsonValue::as_bool).unwrap_or(false);
        let changed = match name {
            "title" => {
                self.state.title = str_val(value);
                true
            }
            "text" => {
                self.state.text = str_val(value);
                true
            }
            "placeholder" => {
                self.state.placeholder = str_val(value);
                true
            }
            "primary" => {
                self.state.primary = bool_val(value);
                true
            }
            "checked" => {
                self.state.checked = bool_val(value);
                true
            }
            "disabled" => {
                self.state.disabled = bool_val(value);
                true
            }
            "selected" => {
                self.state.selected = value.and_then(JsonValue::as_i64).unwrap_or(-1) as isize;
                true
            }
            "items" => {
                self.state.items = value
                    .and_then(JsonValue::as_array)
                    .map(|arr| {
                        arr.iter()
                            .filter_map(JsonValue::as_str)
                            .map(str::to_owned)
                            .collect()
                    })
                    .unwrap_or_default();
                true
            }
            _ => false,
        };
        if changed {
            self.apply();
        }
    }
}

fn make(kind: Kind, context: ComponentContext) -> Box<dyn NativeComponent> {
    let mtm = MainThreadMarker::new().expect("components are made on the main thread");
    let target = Target::new(mtm, kind, context.clone());
    let rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(160.0, 24.0));
    let cls = match kind {
        Kind::Button | Kind::Checkbox => class(c"NSButton"),
        Kind::Segmented => class(c"NSSegmentedControl"),
        Kind::TextField => class(c"NSTextField"),
    };
    // SAFETY: documented AppKit initializer and control configuration selectors.
    let view: Retained<NSView> = unsafe {
        let view: Retained<NSView> = msg_send![msg_send![cls, alloc], initWithFrame: rect];
        let v: &AnyObject = &view;
        match kind {
            Kind::Button => {
                let _: () = msg_send![v, setTarget: &*target];
                let action: Sel = sel!(act:);
                let _: () = msg_send![v, setAction: action];
            }
            Kind::Checkbox => {
                let _: () = msg_send![v, setButtonType: 3_usize];
                let _: () = msg_send![v, setTarget: &*target];
                let action: Sel = sel!(act:);
                let _: () = msg_send![v, setAction: action];
            }
            Kind::Segmented => {
                let _: () = msg_send![v, setTrackingMode: 0_usize];
                let _: () = msg_send![v, setSegmentDistribution: 1_isize];
                let _: () = msg_send![v, setTarget: &*target];
                let action: Sel = sel!(act:);
                let _: () = msg_send![v, setAction: action];
            }
            Kind::TextField => {
                let _: () = msg_send![v, setBezeled: true];
                let _: () = msg_send![v, setBezelStyle: 1_usize];
                let _: () = msg_send![v, setEditable: true];
                let _: () = msg_send![v, setSelectable: true];
                let _: () = msg_send![v, setDelegate: &*target];
            }
        }
        view
    };
    let component = Control {
        kind,
        view,
        _target: target,
        context,
        state: State {
            selected: -1,
            ..State::default()
        },
    };
    component.apply();
    Box::new(component)
}

pub(super) fn register(components: &Components) {
    for (name, kind) in KINDS {
        components.register(
            name,
            Rc::new(move |context: ComponentContext| make(kind, context)),
        );
    }
}
