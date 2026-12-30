use gpui_kit::prelude::*;
use gpui_kit::{
    AnyView, AnyWindowHandle, App, Bounds, Entity, TestAppContext, Window, WindowBounds,
    WindowOptions, div, point, px, size,
};

use crate::gallery::registry::GallerySection;

struct Blank;

impl Render for Blank {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

struct SectionHost(AnyView);

impl Render for SectionHost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.0.clone())
    }
}

fn open_sized<V: Render>(
    cx: &mut TestAppContext,
    width: f32,
    height: f32,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
) -> AnyWindowHandle {
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds {
            origin: point(px(0.), px(0.)),
            size: size(px(width), px(height)),
        })),
        ..WindowOptions::default()
    };
    let (handle, _) = cx
        .foreground_executor()
        .block_test(cx.update(|cx| gpui_kit::open_window(options, cx, build)))
        .expect("test window must open");
    handle
}

fn every_section_renders_a_frame(
    cx: &mut TestAppContext,
    register: fn(&mut Vec<GallerySection>, &mut Window, &mut App),
) {
    cx.update(gpui_kit::init);
    let window = open_sized(cx, 800., 600., |_, cx| cx.new(|_| Blank));
    let sections = window
        .update(cx, move |_, window, cx| {
            let mut sections = vec![];
            register(&mut sections, window, cx);
            sections
        })
        .expect("family registers its sections");
    assert!(!sections.is_empty());

    for section in sections {
        // why: a typed window handle leases the root entity, and window.draw leases it again.
        let host = open_sized(cx, 900., 700., move |_, cx| {
            cx.new(|_| SectionHost(section.view()))
        });
        host.update(cx, |_, window, cx| window.draw(cx).clear(cx))
            .expect("a section must survive its first frame");
    }
}

#[gpui_kit::test]
fn buttons_render_a_frame(cx: &mut TestAppContext) {
    every_section_renders_a_frame(cx, super::buttons::register);
}

#[gpui_kit::test]
fn controls_render_a_frame(cx: &mut TestAppContext) {
    every_section_renders_a_frame(cx, super::controls::register);
}

#[gpui_kit::test]
fn inputs_render_a_frame(cx: &mut TestAppContext) {
    every_section_renders_a_frame(cx, super::inputs::register);
}

#[gpui_kit::test]
fn pickers_render_a_frame(cx: &mut TestAppContext) {
    every_section_renders_a_frame(cx, super::pickers::register);
}
