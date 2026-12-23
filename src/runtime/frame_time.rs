use std::sync::atomic::{AtomicU64, Ordering};

pub(crate) const SLOW_FRAME_THRESHOLD_US: u64 = 4_000;

static LAST_FRAME_TIME_US: AtomicU64 = AtomicU64::new(0);

pub(crate) fn store_frame_time(elapsed_us: u64) {
    LAST_FRAME_TIME_US.store(elapsed_us, Ordering::Relaxed);
}

pub fn last_frame_time_us() -> u64 {
    LAST_FRAME_TIME_US.load(Ordering::Relaxed)
}

pub fn slow_frame_threshold_us() -> u64 {
    SLOW_FRAME_THRESHOLD_US
}

pub(crate) fn is_slow_frame(elapsed_us: u64) -> bool {
    elapsed_us > SLOW_FRAME_THRESHOLD_US
}
