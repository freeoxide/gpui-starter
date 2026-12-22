use gpui_kit::component::IconName;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Page {
    Home,
    Form,
    Settings,
    Notifications,
    Diagnostics,
    QueryPlayground,
    QueryDevToolsV2,
    ErrorPlayground,
    About,
    SystemControls,
    Gallery,
    CanvasShowcase,
    InfiniteCanvas,
    MultiuserCanvas,
    FloatingUi,
    ImageEditor,
    Microphone,
    Audio,
    Analytics,
    Music,
    SignIn,
    DesktopWidgets,
    Wgpu,
    ShaderCanvas,
    ModelViewer,
}

impl Page {
    pub fn title(&self) -> &'static str {
        match self {
            Page::Home => "Home",
            Page::Form => "Form",
            Page::Settings => "Settings",
            Page::Notifications => "Notifications",
            Page::Diagnostics => "Diagnostics",
            Page::QueryPlayground => "Query Playground",
            Page::QueryDevToolsV2 => "Query DevTools V2",
            Page::ErrorPlayground => "Error Playground",
            Page::About => "About",
            Page::SystemControls => "System Controls",
            Page::Gallery => "Gallery",
            Page::CanvasShowcase => "Canvas Showcase",
            Page::InfiniteCanvas => "Infinite Canvas",
            Page::MultiuserCanvas => "Shared Canvas",
            Page::FloatingUi => "Floating UI",
            Page::ImageEditor => "Image Editor",
            Page::Microphone => "Microphone",
            Page::Audio => "Audio",
            Page::Analytics => "Analytics",
            Page::Music => "Music",
            Page::SignIn => "Sign In",
            Page::DesktopWidgets => "Desktop Widgets",
            Page::Wgpu => "WGPU",
            Page::ShaderCanvas => "Shader Canvas",
            Page::ModelViewer => "Model Viewer",
        }
    }

    pub const fn title_key(self) -> &'static str {
        match self {
            Page::Home => "nav_home",
            Page::Form => "nav_form",
            Page::Settings => "nav_settings",
            Page::Notifications => "nav_notifications",
            Page::Diagnostics => "nav_diagnostics",
            Page::QueryPlayground => "nav_query_playground",
            Page::QueryDevToolsV2 => "nav_query_devtools_v2",
            Page::ErrorPlayground => "nav_error_playground",
            Page::About => "nav_about",
            Page::SystemControls => "nav_system_controls",
            Page::Gallery => "nav_gallery",
            Page::CanvasShowcase => "nav_canvas_showcase",
            Page::InfiniteCanvas => "nav_infinite_canvas",
            Page::MultiuserCanvas => "nav_multiuser_canvas",
            Page::FloatingUi => "nav_floating_ui",
            Page::ImageEditor => "nav_image_editor",
            Page::Microphone => "nav_microphone",
            Page::Audio => "nav_audio",
            Page::Analytics => "nav_analytics",
            Page::Music => "nav_music",
            Page::SignIn => "nav_sign_in",
            Page::DesktopWidgets => "nav_desktop_widgets",
            Page::Wgpu => "nav_wgpu",
            Page::ShaderCanvas => "nav_shader_canvas",
            Page::ModelViewer => "nav_model_viewer",
        }
    }

    pub fn localized_title(&self) -> String {
        crate::i18n::localize(self.title_key())
    }

    pub const fn host(self) -> &'static str {
        match self {
            Page::Home => "home",
            Page::Form => "form",
            Page::Settings => "settings",
            Page::Notifications => "notifications",
            Page::Diagnostics => "diagnostics",
            Page::ErrorPlayground => "error-playground",
            Page::QueryPlayground => "query-playground",
            Page::QueryDevToolsV2 => "query-devtools-v2",
            Page::About => "about",
            Page::SystemControls => "system-controls",
            Page::Gallery => "gallery",
            Page::CanvasShowcase => "canvas-showcase",
            Page::InfiniteCanvas => "infinite-canvas",
            Page::MultiuserCanvas => "multiuser-canvas",
            Page::FloatingUi => "floating-ui",
            Page::ImageEditor => "image-editor",
            Page::Microphone => "microphone",
            Page::Audio => "audio",
            Page::Analytics => "analytics",
            Page::Music => "music",
            Page::SignIn => "sign-in",
            Page::DesktopWidgets => "desktop-widgets",
            Page::Wgpu => "wgpu",
            Page::ShaderCanvas => "shader-canvas",
            Page::ModelViewer => "model-viewer",
        }
    }

    pub fn from_host(host: &str) -> Option<Self> {
        Self::all().iter().copied().find(|p| p.host() == host)
    }

    pub fn icon(&self) -> IconName {
        match self {
            Page::Home => IconName::Inbox,
            Page::Form => IconName::File,
            Page::Settings => IconName::Settings2,
            Page::Notifications => IconName::Bell,
            Page::Diagnostics => IconName::Info,
            Page::QueryPlayground => IconName::Play,
            Page::QueryDevToolsV2 => IconName::LayoutDashboard,
            Page::ErrorPlayground => IconName::TriangleAlert,
            Page::About => IconName::Info,
            // why: SlidersHorizontal is full-catalog only and renders blank natively; Settings2 stands in.
            Page::SystemControls => IconName::Settings2,
            Page::Gallery => IconName::GalleryVerticalEnd,
            Page::CanvasShowcase => IconName::Palette,
            Page::InfiniteCanvas => IconName::Frame,
            Page::MultiuserCanvas => IconName::User,
            Page::FloatingUi => IconName::PanelLeft,
            // why: full-catalog Image renders blank natively; Frame stands in.
            Page::ImageEditor => IconName::Frame,
            Page::Microphone => IconName::Mic,
            // why: AudioLines is full-catalog only and renders blank natively; Play stands in.
            Page::Audio => IconName::Play,
            Page::Analytics => IconName::ChartPie,
            // why: Music is full-catalog only and renders blank natively; Play stands in.
            Page::Music => IconName::Play,
            Page::SignIn => IconName::User,
            Page::DesktopWidgets => IconName::PanelBottom,
            Page::Wgpu => IconName::Cpu,
            Page::ShaderCanvas => IconName::Palette,
            // why: the icon subset ships no box/cube, so Globe stands in.
            Page::ModelViewer => IconName::Globe,
        }
    }

    pub fn all() -> &'static [Page] {
        &[
            Page::Home,
            #[cfg(feature = "form")]
            Page::Form,
            Page::Settings,
            #[cfg(feature = "notifications")]
            Page::Notifications,
            #[cfg(feature = "diagnostics")]
            Page::Diagnostics,
            #[cfg(feature = "query")]
            Page::QueryPlayground,
            #[cfg(feature = "query-devtools")]
            Page::QueryDevToolsV2,
            Page::ErrorPlayground,
            Page::About,
            #[cfg(feature = "system-controls")]
            Page::SystemControls,
            #[cfg(feature = "gallery")]
            Page::Gallery,
            #[cfg(feature = "canvas-showcase")]
            Page::CanvasShowcase,
            #[cfg(feature = "infinite-canvas")]
            Page::InfiniteCanvas,
            #[cfg(feature = "collab-canvas")]
            Page::MultiuserCanvas,
            #[cfg(feature = "floating-ui")]
            Page::FloatingUi,
            #[cfg(feature = "image-editor")]
            Page::ImageEditor,
            #[cfg(feature = "microphone")]
            Page::Microphone,
            #[cfg(feature = "audio")]
            Page::Audio,
            #[cfg(feature = "analytics")]
            Page::Analytics,
            #[cfg(feature = "music")]
            Page::Music,
            #[cfg(feature = "sign-in")]
            Page::SignIn,
            #[cfg(feature = "desktop-widgets")]
            Page::DesktopWidgets,
            #[cfg(feature = "wgpu")]
            Page::Wgpu,
            #[cfg(feature = "shader-canvas")]
            Page::ShaderCanvas,
            #[cfg(feature = "model-viewer")]
            Page::ModelViewer,
        ]
    }
}
