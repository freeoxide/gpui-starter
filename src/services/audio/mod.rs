use gpui_kit::App;
#[cfg(not(target_family = "wasm"))]
use gpui_kit::AppContext as _;

mod decode;
mod demo;
mod engine;
#[cfg(not(target_family = "wasm"))]
mod output;
mod peaks;
mod transport;

pub use decode::{AudioError, DecodedAudio, decode_bytes};
#[cfg(not(target_family = "wasm"))]
pub(crate) use demo::{chords_wav, sweep_wav};
pub use engine::{AudioEngine, AudioMeta, OutputDevice, PlaybackStatus};
pub use peaks::{PEAK_COLUMNS, PeakColumn, WaveformPeaks};

#[cfg(test)]
#[path = "mod.test.rs"]
mod mod_test;

pub fn initialize(cx: &mut App) {
    #[cfg(target_family = "wasm")]
    crate::capabilities::set(
        crate::capabilities::Capability::AUDIO_PLAYBACK,
        crate::capabilities::CapabilityStatus {
            supported: false,
            enabled: false,
            degraded: false,
            reason: Some("cpal output requires a native host".into()),
            last_error: None,
        },
        cx,
    );
    #[cfg(not(target_family = "wasm"))]
    cx.spawn(async move |cx| {
        let devices = cx
            .background_spawn(async move { output::enumerate() })
            .await;
        let status = if devices.is_empty() {
            crate::capabilities::CapabilityStatus::degraded("no output device found")
        } else {
            crate::capabilities::CapabilityStatus::supported_enabled()
        };
        cx.update(|cx| {
            crate::capabilities::set(crate::capabilities::Capability::AUDIO_PLAYBACK, status, cx)
        });
    })
    .detach();
}
