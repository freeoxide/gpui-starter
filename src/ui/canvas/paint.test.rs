// why: a glob import pulls in gpui's test proc-macro, so bare #[test] recurses infinitely.
use gpui_kit::{FillRule, PathStyle, Pixels, point, px};

use super::grid_step;
use super::rect_outline;
use super::scaled_stroke_points;
use super::smoothed_segments;
use crate::ui::canvas::StrokeStyle;

fn assert_px_eq(actual: Pixels, expected: Pixels) {
    assert!(
        (actual.as_f32() - expected.as_f32()).abs() < 0.01,
        "expected ~{expected:?}, got {actual:?}"
    );
}

#[test]
fn grid_step_doubles_until_it_reaches_the_minor_target() {
    assert_px_eq(grid_step(px(16.), 1.), px(32.));
}

#[test]
fn grid_step_doubles_repeatedly_under_low_zoom() {
    assert_px_eq(grid_step(px(16.), 0.25), px(128.));
}

#[test]
fn grid_step_halves_once_under_high_zoom() {
    assert_px_eq(grid_step(px(16.), 4.), px(8.));
}

#[test]
fn grid_step_keeps_the_screen_step_between_the_targets_across_zooms() {
    for zoom in [0.05, 0.1, 0.25, 0.5, 1., 2., 4., 8., 32.] {
        let screen_step = grid_step(px(16.), zoom) * zoom;
        assert!(
            screen_step.as_f32() >= 32. && screen_step.as_f32() < 64.,
            "zoom {zoom} produced screen step {screen_step:?}"
        );
    }
}

#[test]
fn smoothed_segments_return_midpoint_targets_with_source_controls() {
    let points = vec![
        point(px(0.), px(0.)),
        point(px(10.), px(0.)),
        point(px(10.), px(10.)),
    ];
    let segments = smoothed_segments(&points);
    assert_eq!(segments.len(), 1);
    let (to, ctrl) = segments[0];
    assert_px_eq(to.x, px(10.));
    assert_px_eq(to.y, px(5.));
    assert_px_eq(ctrl.x, px(10.));
    assert_px_eq(ctrl.y, px(0.));
}

#[test]
fn smoothed_segments_skip_short_paths() {
    assert!(smoothed_segments(&[]).is_empty());
    assert!(smoothed_segments(&[point(px(1.), px(1.))]).is_empty());
    let two = smoothed_segments(&[point(px(1.), px(1.)), point(px(5.), px(5.))]);
    assert!(two.is_empty());
}

#[test]
fn stroke_points_scale_by_zoom_around_the_doc_bounds_origin() {
    let points = vec![
        point(px(10.), px(10.)),
        point(px(60.), px(10.)),
        point(px(60.), px(60.)),
    ];
    let scaled = scaled_stroke_points(&points, point(px(9.), px(9.)), 2.);
    assert_eq!(scaled.len(), 3);
    assert_px_eq(scaled[0].x, px(2.));
    assert_px_eq(scaled[0].y, px(2.));
    assert_px_eq(scaled[1].x, px(102.));
    assert_px_eq(scaled[1].y, px(2.));
    assert_px_eq(scaled[2].x, px(102.));
    assert_px_eq(scaled[2].y, px(102.));
}

#[test]
fn rect_outlines_bypass_the_stroker_only_when_solid_and_non_degenerate() {
    let solid = StrokeStyle {
        width: px(2.),
        ..Default::default()
    };
    let dashed = StrokeStyle {
        dash: Some(vec![px(4.)]),
        ..solid.clone()
    };
    let invisible = StrokeStyle {
        width: px(0.),
        ..solid.clone()
    };
    let is_filled_ring = |width: f32, height: f32, stroke: &StrokeStyle| {
        let builder = rect_outline(px(width), px(height), stroke, 1.);
        matches!(builder.style, PathStyle::Fill(options) if options.fill_rule == FillRule::EvenOdd)
    };
    assert!(is_filled_ring(10., 10., &solid));
    assert!(is_filled_ring(1., 10., &solid));
    assert!(!is_filled_ring(10., 10., &dashed));
    assert!(!is_filled_ring(10., 10., &invisible));
    assert!(!is_filled_ring(0., 10., &solid));
    assert!(!is_filled_ring(-10., 10., &solid));
}
