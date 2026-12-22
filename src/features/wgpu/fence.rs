use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use anyhow::Result;

const LOG: &str = "gpui_starter::wgpu_fence";

// why: wgpu's internal waits allow 30s each and the Metal wedge sits below them.
pub(in crate::features::wgpu) const FRAME_DEADLINE: Duration = Duration::from_secs(5);

pub(in crate::features::wgpu) const INIT_DEADLINE: Duration = Duration::from_secs(15);

#[derive(Debug, thiserror::Error)]
pub enum FenceError {
    #[error(
        "wgpu render missed its {secs}s deadline; engine poisoned (wedged render thread detached)"
    )]
    Deadline { secs: u64 },

    #[error(
        "wgpu engine poisoned by an earlier missed render deadline; rebuild the engine to retry"
    )]
    Poisoned,

    #[error("wgpu adapter/device init timed out after {secs}s")]
    InitTimeout { secs: u64 },

    #[error("{work}")]
    Work { work: anyhow::Error },

    #[error("spawning wgpu worker thread: {reason}")]
    Spawn { reason: String },

    #[error("wgpu worker panicked: {message}")]
    Panic { message: String },
}

impl FenceError {
    pub(in crate::features::wgpu) fn into_anyhow(self) -> anyhow::Error {
        match self {
            Self::Work { work } => work,
            other => anyhow::Error::new(other),
        }
    }
}

pub(in crate::features::wgpu) fn run_bounded<T, F>(
    name: &'static str,
    deadline: Duration,
    work: F,
) -> std::result::Result<T, FenceError>
where
    F: FnOnce() -> Result<T> + Send + 'static,
    T: Send + 'static,
{
    let (tx, rx) = mpsc::channel();
    let spawned = thread::Builder::new()
        .name(name.into())
        .spawn(move || {
            let _ = tx.send(work());
        })
        .map_err(|err| FenceError::Spawn {
            reason: err.to_string(),
        })?;
    match rx.recv_timeout(deadline) {
        Ok(worked) => {
            let _ = spawned.join();
            worked.map_err(|work| FenceError::Work { work })
        }
        Err(RecvTimeoutError::Timeout) => Err(FenceError::Deadline {
            secs: deadline.as_secs(),
        }),
        Err(RecvTimeoutError::Disconnected) => Err(FenceError::Panic {
            message: panic_message(spawned.join()),
        }),
    }
}

fn panic_message(joined: thread::Result<()>) -> String {
    match joined {
        Ok(()) => String::from("worker exited without reporting"),
        Err(payload) => {
            if let Some(msg) = payload.downcast_ref::<&'static str>() {
                (*msg).to_string()
            } else if let Some(msg) = payload.downcast_ref::<String>() {
                msg.clone()
            } else {
                String::from("unknown panic payload")
            }
        }
    }
}

pub(in crate::features::wgpu) struct EngineFence {
    tripped: AtomicBool,
}

impl EngineFence {
    pub(in crate::features::wgpu) const fn new() -> Self {
        Self {
            tripped: AtomicBool::new(false),
        }
    }

    pub(in crate::features::wgpu) fn poisoned(&self) -> bool {
        self.tripped.load(Ordering::Acquire)
    }

    pub(in crate::features::wgpu) fn run<T, F>(
        &self,
        deadline: Duration,
        work: F,
    ) -> std::result::Result<T, FenceError>
    where
        F: FnOnce() -> Result<T> + Send + 'static,
        T: Send + 'static,
    {
        if self.poisoned() {
            return Err(FenceError::Poisoned);
        }
        match run_bounded("wgpu-render", deadline, work) {
            Err(err @ FenceError::Deadline { .. }) => {
                tracing::warn!(target: LOG, "wgpu render missed its deadline; poisoning engine");
                self.tripped.store(true, Ordering::Release);
                Err(err)
            }
            other => other,
        }
    }
}

#[cfg(test)]
#[path = "fence.test.rs"]
mod fence_test;
