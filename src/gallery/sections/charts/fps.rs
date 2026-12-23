use gpui_kit::base::ElementExt as _;
use gpui_kit::component::{ActiveTheme as _, Sizable as _, button::Button, h_flex, v_flex};
use gpui_kit::*;
use std::rc::Rc;

use crate::gallery::registry::GallerySection;

const HILBERT_SIZE: f32 = 200.;
const HILBERT_ITERATIONS: u32 = 1;
const SUBDIVISIONS: usize = 6;

const CELL_FILL: f32 = 0.96;

// why: GPUI has no per-vertex colors and a path carries one color.
const SEGMENT_POINTS: usize = 6;

const CURVE_STEP: usize = 1;
const MAX_CURVES: usize = 48;

const EYE_DISTANCE: f32 = 620.;
const CURSOR_EASING: f32 = 0.08;
// why: std::time::Instant has no wasm32 implementation, so the spin advances per frame.
const FRAMES_PER_SECOND: f32 = 60.;

#[derive(Clone, Copy, Default)]
struct Vec3 {
    x: f32,
    y: f32,
    z: f32,
}

impl Vec3 {
    fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}

struct HilbertScene {
    points: Rc<Vec<Vec3>>,
    curve_radius: f32,
    palettes: Rc<[Vec<Hsla>; 3]>,
    curves: usize,
    cursor_tilt: Point<f32>,
    tilt: Point<f32>,
    frame: usize,
    frame_bounds: Bounds<Pixels>,
}

impl HilbertScene {
    pub fn view(_window: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self::new())
    }

    fn new() -> Self {
        let points = Rc::new(hilbert_spline());
        let curve_radius = points
            .iter()
            .map(|v| (v.x * v.x + v.y * v.y + v.z * v.z).sqrt())
            .fold(0., f32::max);
        let palettes = Rc::new([
            color_scheme(&points, Scheme::CyanByX),
            color_scheme(&points, Scheme::MagentaByY),
            color_scheme(&points, Scheme::Rainbow),
        ]);

        Self {
            points,
            curve_radius,
            palettes,
            curves: 6,
            cursor_tilt: point(0., 0.),
            tilt: point(0., 0.),
            frame: 0,
            frame_bounds: Bounds::default(),
        }
    }

    fn render_curves(&self) -> impl IntoElement {
        let points = self.points.clone();
        let palettes = self.palettes.clone();
        let fit_diameter = 2. * max_projected_radius(self.curve_radius);
        let curves = self.curves;
        let tilt = self.tilt;
        let spin = self.frame as f32 / FRAMES_PER_SECOND * 0.35;

        canvas(
            |_, _, _| (),
            move |bounds: Bounds<Pixels>, _, window: &mut Window, _| {
                let columns = (curves as f32).sqrt().ceil().max(1.) as usize;
                let rows = curves.div_ceil(columns);
                let cell = size(
                    bounds.size.width / columns as f32,
                    bounds.size.height / rows as f32,
                );
                let scale = cell.width.min(cell.height).as_f32() / fit_diameter * CELL_FILL;

                let mut projected: Vec<Point<f32>> = Vec::with_capacity(points.len());
                for index in 0..curves {
                    let column = index % columns;
                    let row = index / columns;
                    let center = point(
                        (bounds.origin.x + cell.width * (column as f32 + 0.5)).as_f32(),
                        (bounds.origin.y + cell.height * (row as f32 + 0.5)).as_f32(),
                    );
                    let direction = if index % 2 == 0 { 1. } else { -1. };
                    let yaw = spin * direction + index as f32 * 0.4 + tilt.x;
                    let pitch = tilt.y;

                    projected.clear();
                    for vertex in points.iter() {
                        projected.push(project(*vertex, yaw, pitch, center, scale));
                    }
                    paint_gradient_curve(window, &projected, &palettes[index % palettes.len()]);
                }
            },
        )
        .absolute()
        .size_full()
    }

    fn render_load_controls(&self, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .gap_2()
            .items_center()
            .child(
                Button::new("hilbert-fewer")
                    .outline()
                    .small()
                    .label("− load")
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.curves = this.curves.saturating_sub(CURVE_STEP).max(1);
                        cx.notify();
                    })),
            )
            .child(format!("{} curves", self.curves))
            .child(
                Button::new("hilbert-more")
                    .outline()
                    .small()
                    .label("+ load")
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.curves = (this.curves + CURVE_STEP).min(MAX_CURVES);
                        cx.notify();
                    })),
            )
    }
}

impl Render for HilbertScene {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        window.request_animation_frame();

        self.tilt.x += (self.cursor_tilt.x - self.tilt.x) * CURSOR_EASING;
        self.tilt.y += (self.cursor_tilt.y - self.tilt.y) * CURSOR_EASING;
        self.frame += 1;

        let scene = cx.entity();
        v_flex()
            .w_full()
            .gap_4()
            .p_4()
            .child(self.render_load_controls(cx))
            .child(
                div()
                    .id("hilbert-canvas")
                    .relative()
                    .w_full()
                    .h(rems(25.))
                    .bg(black())
                    .overflow_hidden()
                    .rounded(cx.theme().radius_lg)
                    .on_prepaint(move |bounds, _, cx| {
                        scene.update(cx, |this, _| this.frame_bounds = bounds);
                    })
                    .on_mouse_move(cx.listener(move |this, event: &MouseMoveEvent, _, _| {
                        let bounds = this.frame_bounds;
                        if bounds.size.width <= px(0.) || bounds.size.height <= px(0.) {
                            return;
                        }
                        this.cursor_tilt = point(
                            ((event.position.x - bounds.origin.x) / bounds.size.width - 0.5) * 2.4,
                            ((event.position.y - bounds.origin.y) / bounds.size.height - 0.5) * 1.2,
                        );
                    }))
                    .child(self.render_curves()),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child(
                        "Move the cursor over the canvas to tilt the view. The load buttons \
                        change how many curves each frame paints. This scene comes from \
                        fps_monitor; its gpui-fps HUD is not an app dependency.",
                    ),
            )
    }
}

fn paint_gradient_curve(window: &mut Window, projected: &[Point<f32>], colors: &[Hsla]) {
    let mut start = 0;
    while start + 1 < projected.len() {
        let end = (start + SEGMENT_POINTS).min(projected.len() - 1);
        let run = &projected[start..=end];
        // why: a non-finite coordinate fails the whole path build.
        if run.iter().any(|v| !v.x.is_finite() || !v.y.is_finite()) {
            start = end;
            continue;
        }

        let mut path = PathBuilder::stroke(px(1.));
        path.move_to(point(px(run[0].x), px(run[0].y)));
        for vertex in &run[1..] {
            path.line_to(point(px(vertex.x), px(vertex.y)));
        }
        if let Ok(path) = path.build() {
            window.paint_path(path, colors[(start + end) / 2]);
        }
        start = end;
    }
}

fn project(vertex: Vec3, yaw: f32, pitch: f32, center: Point<f32>, scale: f32) -> Point<f32> {
    let (sin_yaw, cos_yaw) = yaw.sin_cos();
    let x = vertex.x * cos_yaw + vertex.z * sin_yaw;
    let z = vertex.z * cos_yaw - vertex.x * sin_yaw;

    let (sin_pitch, cos_pitch) = pitch.sin_cos();
    let y = vertex.y * cos_pitch - z * sin_pitch;
    let z = z * cos_pitch + vertex.y * sin_pitch;

    let depth = (EYE_DISTANCE + z).max(1.);
    let perspective = EYE_DISTANCE / depth;
    point(
        center.x + x * perspective * scale,
        center.y + y * perspective * scale,
    )
}

fn max_projected_radius(radius: f32) -> f32 {
    let radial = (EYE_DISTANCE * EYE_DISTANCE - radius * radius).max(1.);
    radius * EYE_DISTANCE / radial.sqrt()
}

#[derive(Clone, Copy)]
enum Scheme {
    CyanByX,
    MagentaByY,
    Rainbow,
}

fn color_scheme(points: &[Vec3], scheme: Scheme) -> Vec<Hsla> {
    points
        .iter()
        .enumerate()
        .map(|(index, vertex)| match scheme {
            Scheme::CyanByX => hsla(0.6, 1., (-vertex.x / 200.).max(0.) + 0.5, 1.),
            Scheme::MagentaByY => hsla(0.9, 1., (-vertex.y / 200.).max(0.) + 0.5, 1.),
            Scheme::Rainbow => hsla(index as f32 / points.len() as f32, 1., 0.5, 1.),
        })
        .collect()
}

fn hilbert_spline() -> Vec<Vec3> {
    let mut control = Vec::new();
    hilbert3d(
        Vec3::default(),
        HILBERT_SIZE,
        HILBERT_ITERATIONS,
        [0, 1, 2, 3, 4, 5, 6, 7],
        &mut control,
    );

    let samples = control.len() * SUBDIVISIONS;
    (0..=samples)
        .map(|index| catmull_rom(&control, index as f32 / samples as f32))
        .collect()
}

fn hilbert3d(center: Vec3, size: f32, iterations: u32, v: [usize; 8], out: &mut Vec<Vec3>) {
    let half = size / 2.;
    let corners = [
        Vec3::new(center.x - half, center.y + half, center.z - half),
        Vec3::new(center.x - half, center.y + half, center.z + half),
        Vec3::new(center.x - half, center.y - half, center.z + half),
        Vec3::new(center.x - half, center.y - half, center.z - half),
        Vec3::new(center.x + half, center.y - half, center.z - half),
        Vec3::new(center.x + half, center.y - half, center.z + half),
        Vec3::new(center.x + half, center.y + half, center.z + half),
        Vec3::new(center.x + half, center.y + half, center.z - half),
    ];
    let vec = v.map(|index| corners[index]);

    let Some(iterations) = iterations.checked_sub(1) else {
        out.extend_from_slice(&vec);
        return;
    };

    let [v0, v1, v2, v3, v4, v5, v6, v7] = v;
    let children = [
        [v0, v3, v4, v7, v6, v5, v2, v1],
        [v0, v7, v6, v1, v2, v5, v4, v3],
        [v0, v7, v6, v1, v2, v5, v4, v3],
        [v2, v3, v0, v1, v6, v7, v4, v5],
        [v2, v3, v0, v1, v6, v7, v4, v5],
        [v4, v3, v2, v5, v6, v1, v0, v7],
        [v4, v3, v2, v5, v6, v1, v0, v7],
        [v6, v5, v2, v1, v0, v3, v4, v7],
    ];
    for (child, order) in vec.iter().zip(children) {
        hilbert3d(*child, half, iterations, order, out);
    }
}

fn catmull_rom(control: &[Vec3], t: f32) -> Vec3 {
    if control.is_empty() {
        return Vec3::default();
    }
    if control.len() == 1 {
        return control[0];
    }

    let spans = control.len() - 1;
    let scaled = t.clamp(0., 1.) * spans as f32;
    let span = (scaled as usize).min(spans - 1);
    let local = scaled - span as f32;

    let at = |index: isize| control[(index.clamp(0, spans as isize)) as usize];
    let (p0, p1, p2, p3) = (
        at(span as isize - 1),
        at(span as isize),
        at(span as isize + 1),
        at(span as isize + 2),
    );

    let knot = |from: Vec3, to: Vec3| distance3(from, to).sqrt().max(1e-3);
    let t0 = 0.;
    let t1 = t0 + knot(p0, p1);
    let t2 = t1 + knot(p1, p2);
    let t3 = t2 + knot(p2, p3);
    let t = t1 + (t2 - t1) * local;

    let a1 = lerp3(p0, p1, (t - t0) / (t1 - t0));
    let a2 = lerp3(p1, p2, (t - t1) / (t2 - t1));
    let a3 = lerp3(p2, p3, (t - t2) / (t3 - t2));
    let b1 = lerp3(a1, a2, (t - t0) / (t2 - t0));
    let b2 = lerp3(a2, a3, (t - t1) / (t3 - t1));
    lerp3(b1, b2, (t - t1) / (t2 - t1))
}

fn distance3(a: Vec3, b: Vec3) -> f32 {
    let (dx, dy, dz) = (a.x - b.x, a.y - b.y, a.z - b.z);
    (dx * dx + dy * dy + dz * dz).sqrt()
}

fn lerp3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    Vec3::new(
        a.x + (b.x - a.x) * t,
        a.y + (b.y - a.y) * t,
        a.z + (b.z - a.z) * t,
    )
}

pub fn register(sections: &mut Vec<GallerySection>, window: &mut Window, cx: &mut App) {
    sections.push(GallerySection::new(
        "hilbert-curves",
        "Hilbert Curves",
        "Rotating Hilbert-curve scene painted as short gradient paths, with a load knob for the per-frame draw.",
        HilbertScene::view(window, cx),
    ));
}
