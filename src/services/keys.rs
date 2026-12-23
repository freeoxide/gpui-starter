use gpui_kit::component::kbd::Kbd;
use gpui_kit::{Action, App, KeyBinding, KeyBindingContextPredicate, Keystroke, OperatingSystem};

// why: cmd- would bind the Windows key off macOS, which the OS mostly intercepts.
pub const TOGGLE_SEARCH: &str = "secondary-k";
pub const TOGGLE_SIDEBAR: &str = "secondary-b";
pub const TOGGLE_QUICK_FLOAT: &str = "alt-shift-d";

pub fn page(i: usize) -> String {
    format!("secondary-{}", i + 1)
}

// why: gpui 0.3.10 KeyBinding::new takes only static strings, so dynamic bindings use load.
pub fn binding<A: Action>(
    keystrokes: &str,
    action: A,
    context: Option<&str>,
    cx: &App,
) -> KeyBinding {
    let context = context.map(|c| {
        KeyBindingContextPredicate::parse(c)
            .expect("invalid context constant")
            .into()
    });
    KeyBinding::load(keystrokes, Box::new(action), context, false, None, cx)
        .expect("invalid keystroke constant")
}

pub fn label(keystroke: &str, os: OperatingSystem) -> String {
    Kbd::format(&Keystroke::parse_with_os(keystroke, os).expect("invalid keystroke constant"))
}

#[cfg(test)]
#[path = "keys.test.rs"]
mod keys_test;
