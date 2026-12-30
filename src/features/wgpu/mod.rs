#[cfg(not(target_family = "wasm"))]
pub(crate) mod bindings;
#[cfg(not(target_family = "wasm"))]
mod demos;
#[cfg(not(target_family = "wasm"))]
mod engine;
#[cfg(not(target_family = "wasm"))]
mod fence;
mod frame;
mod math;
mod page;
mod state;

pub use page::WgpuPage;

pub use frame::FpsTracker;

#[cfg(feature = "model-viewer")]
pub(crate) use math::encode_f32_rows;
#[cfg(all(feature = "model-viewer", not(target_family = "wasm")))]
pub(crate) use math::{
    MESH_VERTEX_STRIDE, Mat4, mat4_look_at, mat4_mul, mat4_rotate_y, perspective,
};

#[cfg(not(target_family = "wasm"))]
pub use frame::{bgra_to_render_image, rgba_to_render_image};

#[cfg(not(target_family = "wasm"))]
pub use engine::WgpuEngine;
