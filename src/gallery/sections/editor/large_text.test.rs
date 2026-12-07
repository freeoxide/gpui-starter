use gpui_kit::component::{WindowExt as _, input::InputState};
use gpui_kit::{AnyWindowHandle, Entity, Focusable as _, TestAppContext, WindowOptions};

use super::LargeTextSection;

// Sections read kit globals and per-window Root plugin state, so the window
// opens through gpui_kit::open_window (see buttons/mod.test.rs). The kit
// opens windows asynchronously; block_test sees the open through.
fn open_section(cx: &TestAppContext) -> (AnyWindowHandle, Entity<LargeTextSection>) {
    cx.foreground_executor()
        .block_test(cx.update(|cx| {
            gpui_kit::open_window(WindowOptions::default(), cx, LargeTextSection::view)
        }))
        .expect("test window must open")
}

/// Draws one frame and lets what it deferred run.
fn settle(handle: AnyWindowHandle, cx: &TestAppContext) {
    cx.update(|cx| handle.update(cx, |_, window, cx| window.draw(cx).clear(cx)))
        .expect("the window stays open");
    cx.run_until_parked();
}

fn input_is_focused(
    input: &Entity<InputState>,
    handle: AnyWindowHandle,
    cx: &TestAppContext,
) -> bool {
    cx.update(|cx| {
        handle.update(cx, |_, window, cx| {
            input.focus_handle(cx).is_focused(window)
        })
    })
    .expect("the window stays open")
}

/// The dialog's builder re-runs on every layer rebuild. A focus that is not
/// guarded to the first run pulls the user back into the input on the next
/// frame, so Tab can never reach the dialog's buttons.
#[gpui_kit::test]
async fn tab_leaves_the_input_of_the_go_to_line_dialog(cx: &TestAppContext) {
    cx.update(gpui_kit::init);
    let (handle, section) = open_section(cx);

    let input = cx.update(|cx| {
        let input = section.read(cx).go_to_line_state.clone();
        handle
            .update(cx, |_, window, cx| {
                section.update(cx, |this, cx| this.open_go_to_line(window, cx));
                assert!(window.has_active_dialog(cx), "the dialog must be open");
            })
            .unwrap();
        input
    });
    settle(handle, cx);

    assert!(
        input_is_focused(&input, handle, cx),
        "opening the dialog focuses its input"
    );

    cx.update(|cx| handle.update(cx, |_, window, cx| window.focus_next(cx)))
        .unwrap();
    settle(handle, cx);

    assert!(
        !input_is_focused(&input, handle, cx),
        "a layer rebuild must not pull focus back into the input"
    );
}
