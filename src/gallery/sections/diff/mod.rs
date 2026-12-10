//! Diff section: a read-only unified/split patch viewer with a viewport
//! status line. The fixture is a trimmed pull-request patch plus a long-line file.

use gpui_kit::component::{
    ActiveTheme as _, Selectable as _, StyledExt as _,
    button::Button,
    diff::{Diff, DiffEvent, DiffFile, DiffMode, DiffSide, DiffState},
    h_flex,
    scroll::ScrollbarMode,
    v_flex,
};
use gpui_kit::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement, Render, SharedString,
    Styled, Subscription, Window, div, rems,
};

use crate::gallery::registry::GallerySection;

const PATCH: &str = r#"diff --git a/src/retry.rs b/src/retry.rs
index 30a471b..604db2a 100644
--- a/src/retry.rs
+++ b/src/retry.rs
@@ -9,7 +9,7 @@ impl Default for RetryPolicy {
 impl Default for RetryPolicy {
     fn default() -> Self {
         Self {
-            max_attempts: 3,
+            max_attempts: 5,
             base_delay: Duration::from_millis(100),
         }
     }
@@ -18,7 +18,7 @@ impl RetryPolicy {
 impl RetryPolicy {
     /// Returns the delay before the next attempt.
     pub fn delay(&self, attempt: u32) -> Duration {
-        self.base_delay * attempt
+        self.base_delay * 2_u32.pow(attempt.min(6))
     }
 
     /// Whether another request may be attempted.
@@ -29,4 +29,4 @@ impl RetryPolicy {
 
 pub fn describe(policy: &RetryPolicy) -> String {
-    format!("{} attempts", policy.max_attempts)
+    format!("Up to {} attempts", policy.max_attempts)
 }
diff --git a/src/endpoint.rs b/src/endpoint.rs
--- a/src/endpoint.rs
+++ b/src/endpoint.rs
@@ -1,3 +1,3 @@
-const ENDPOINT: &str = "https://api.example.com/v1/changes?scope=repository&limit=20&include=review-comments&refresh=full";
+const ENDPOINT: &str = "https://api.example.com/v1/changes?scope=repository&limit=100&include=review-comments&refresh=full";
 
 pub fn endpoint() -> &'static str { ENDPOINT }
"#;

const SCROLLBAR_MODES: [(&str, &str, ScrollbarMode); 3] = [
    ("diff-scrollbar-always", "Always", ScrollbarMode::Always),
    (
        "diff-scrollbar-scrolling",
        "Scrolling",
        ScrollbarMode::Scrolling,
    ),
    ("diff-scrollbar-hover", "Hover", ScrollbarMode::Hover),
];

fn fixture_files() -> Vec<DiffFile> {
    DiffFile::parse(PATCH).expect("fixture patch parses")
}

pub struct DiffSection {
    state: Entity<DiffState>,
    scrollbar_mode: ScrollbarMode,
    status: SharedString,
    _observation: Subscription,
    _subscription: Subscription,
}

impl DiffSection {
    pub fn view(_window: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| {
            let state = cx.new(|cx| DiffState::new(fixture_files(), cx));
            Self {
                _observation: cx.observe(&state, |this: &mut Self, _, cx: &mut Context<Self>| {
                    this.refresh_status(cx);
                    cx.notify();
                }),
                // Wheel scrolling bypasses the state, so Scrolled is the
                // only signal that the top visible line moved.
                _subscription: cx.subscribe(&state, |this, _, event: &DiffEvent, cx| {
                    if matches!(event, DiffEvent::Scrolled) {
                        this.refresh_status(cx);
                        cx.notify();
                    }
                }),
                state,
                scrollbar_mode: ScrollbarMode::Scrolling,
                status: "Top visible: not available until layout".into(),
            }
        })
    }

    fn refresh_status(&mut self, cx: &mut Context<Self>) {
        self.status = match self.state.read(cx).top_visible_line(DiffSide::Modified) {
            Some(position) => format!(
                "Top visible: line {} in {}",
                position.line(),
                position.path()
            )
            .into(),
            None => "Top visible: no modified line in view".into(),
        };
    }
}

impl Render for DiffSection {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mode = self.state.read(cx).mode();
        let scrollbar_mode = self.scrollbar_mode;
        v_flex()
            .w_full()
            .gap_3()
            .p_4()
            .child(
                h_flex()
                    .w_full()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(div().text_sm().font_medium().child("Mode"))
                    .child(
                        Button::new("diff-mode-unified")
                            .label("Unified")
                            .selected(mode == DiffMode::Unified)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state
                                    .update(cx, |state, cx| state.set_mode(DiffMode::Unified, cx));
                            })),
                    )
                    .child(
                        Button::new("diff-mode-split")
                            .label("Split")
                            .selected(mode == DiffMode::Split)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state
                                    .update(cx, |state, cx| state.set_mode(DiffMode::Split, cx));
                            })),
                    )
                    .child(div().text_sm().font_medium().child("Horizontal scrollbar"))
                    .children(
                        SCROLLBAR_MODES
                            .iter()
                            .map(|(id, label, candidate)| {
                                let candidate = *candidate;
                                Button::new(*id)
                                    .label(*label)
                                    .selected(scrollbar_mode == candidate)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.scrollbar_mode = candidate;
                                        cx.notify();
                                    }))
                                    .into_any_element()
                            })
                            .collect::<Vec<_>>(),
                    ),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child(self.status.clone()),
            )
            .child(
                div()
                    .w_full()
                    .border_1()
                    .border_color(cx.theme().border)
                    .rounded(cx.theme().radius_lg)
                    .overflow_hidden()
                    .child(
                        Diff::new(&self.state)
                            .w_full()
                            .h(rems(28.))
                            .horizontal_scrollbar_mode(scrollbar_mode),
                    ),
            )
    }
}

pub fn register(sections: &mut Vec<GallerySection>, window: &mut Window, cx: &mut App) {
    sections.push(GallerySection::new(
        "diff",
        "Diff",
        "Read-only unified and split diffs with a viewport event and configurable horizontal scrollbar.",
        DiffSection::view(window, cx),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_patch_parses() {
        let files = fixture_files();

        assert_eq!(files.len(), 2);
        assert!(files[0].path().contains("retry.rs"));
        assert!(files.iter().all(|file| file.has_changes()));
    }
}
