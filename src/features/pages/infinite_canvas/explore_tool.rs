use gpui_kit::{Context, CursorStyle, Point, ScrollDelta, point, px};

use crate::ui::canvas::{
    CanvasPointerEvent, CanvasScrollEvent, CanvasState, CanvasTool, PanTool, ToolContext,
};

pub(crate) const PAGE_MIN_ZOOM: f32 = 0.1;
pub(crate) const PAGE_MAX_ZOOM: f32 = 8.0;
pub(crate) const LABEL_LOD_ZOOM: f32 = 0.5;
pub(crate) const LINE_PX: f32 = 40.;

pub(crate) fn clamp_zoom(z: f32) -> f32 {
    z.clamp(PAGE_MIN_ZOOM, PAGE_MAX_ZOOM)
}

pub(crate) fn page_factor(zoom: f32, factor: f32) -> f32 {
    let desired = clamp_zoom(zoom * factor);
    if (desired - zoom).abs() <= f32::EPSILON {
        1.0
    } else {
        desired / zoom
    }
}

pub(crate) fn lines(delta: &ScrollDelta) -> Point<f32> {
    match delta {
        ScrollDelta::Lines(p) => *p,
        ScrollDelta::Pixels(p) => point(p.x.as_f32() / LINE_PX, p.y.as_f32() / LINE_PX),
    }
}

pub(crate) struct ExploreTool {
    pan: PanTool,
}

impl ExploreTool {
    pub(crate) fn new() -> Self {
        Self {
            pan: PanTool::new(),
        }
    }
}

impl CanvasTool for ExploreTool {
    fn id(&self) -> &'static str {
        "explore"
    }

    fn cursor(&self) -> CursorStyle {
        CursorStyle::OpenHand
    }

    fn pointer_down(
        &mut self,
        event: &CanvasPointerEvent,
        tool: &ToolContext,
        state: &mut CanvasState,
        cx: &mut Context<CanvasState>,
    ) {
        self.pan.pointer_down(event, tool, state, cx);
    }

    fn pointer_move(
        &mut self,
        event: &CanvasPointerEvent,
        tool: &ToolContext,
        state: &mut CanvasState,
        cx: &mut Context<CanvasState>,
    ) {
        self.pan.pointer_move(event, tool, state, cx);
    }

    fn pointer_up(
        &mut self,
        _: &CanvasPointerEvent,
        _: &ToolContext,
        _: &mut CanvasState,
        _: &mut Context<CanvasState>,
    ) {
        self.pan = PanTool::new();
    }

    fn scroll(
        &mut self,
        event: &CanvasScrollEvent,
        _: &ToolContext,
        state: &mut CanvasState,
        cx: &mut Context<CanvasState>,
    ) -> bool {
        if event.modifiers.secondary(cx) {
            let factor = page_factor(state.zoom(), (-lines(&event.delta).y * 0.1).exp());
            if factor != 1.0 {
                state.zoom_at(event.screen_position, factor, cx);
            }
        } else {
            let d = lines(&event.delta);
            state.pan_by(point(px(-d.x * LINE_PX), px(-d.y * LINE_PX)), cx);
        }
        true
    }
}
