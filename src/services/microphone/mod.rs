#[cfg(not(target_family = "wasm"))]
mod capture;
mod controller;
mod demo;
mod meter;
mod permission;
mod types;

pub use controller::MicrophoneState;
pub use controller::{
    MicrophoneSnapshot, demo_only, devices, gain_db, initialize, meter, open_microphone_settings,
    permission_state, refresh_devices, refresh_permission, request_permission, select_device,
    set_gain_db, set_gain_db_live, snapshot, start, status, stop,
};
#[cfg(test)]
pub(crate) use controller::{force_demo_for_tests, seed_devices_for_tests};
pub use demo::DemoSignal;
pub use meter::LevelMeter;
pub use types::{CaptureStatus, DeviceOption, InputDeviceInfo, MicrophonePermissionState, dbfs};
