pub mod init;
#[cfg(not(target_family = "wasm"))]
pub mod reload;
pub mod window;

#[cfg(not(target_family = "wasm"))]
pub use reload::{is_reload_requested, perform_reload, request_reload};

pub use init::init;

pub use window::create_new_window;
