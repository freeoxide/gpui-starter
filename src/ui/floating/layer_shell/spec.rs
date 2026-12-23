#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WidgetLayer {
    Background,
    Bottom,
    #[default]
    Top,
    Overlay,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FloatSurface {
    #[default]
    Window,
    LayerShell,
}

#[derive(Clone, Debug, Default)]
pub struct LayerShellSpec {
    layer: WidgetLayer,
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
impl LayerShellSpec {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn layer(mut self, layer: WidgetLayer) -> Self {
        self.layer = layer;
        self
    }

    pub(crate) fn requested_layer(&self) -> WidgetLayer {
        self.layer
    }
}

#[cfg(test)]
#[path = "spec.test.rs"]
mod spec_test;
