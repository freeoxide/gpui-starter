use brightness::blocking::{Brightness as _, BrightnessDevice};

use crate::system_controls::{BrightnessStatus, ControlState};

pub(super) fn read() -> ControlState<BrightnessStatus> {
    let level = device().and_then(|device| device.get().map_err(|error| error.to_string()));
    match level {
        Ok(percent) => ControlState::Ready(BrightnessStatus {
            level: (percent as f32 / 100.).clamp(0., 1.),
        }),
        Err(error) => ControlState::Unavailable {
            error: error.into(),
        },
    }
}

pub(super) fn apply(level: f32) -> Result<(), String> {
    device()?
        .set((level.clamp(0., 1.) * 100.).round() as u32)
        .map_err(|error| error.to_string())
}

fn device() -> Result<BrightnessDevice, String> {
    brightness::blocking::brightness_devices()
        .find_map(Result::ok)
        .ok_or_else(|| "no backlight devices".to_string())
}
