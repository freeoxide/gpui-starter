use gpui_kit::{App, BorrowAppContext as _, Global};
#[cfg(not(target_family = "wasm"))]
use network_interface::NetworkInterfaceConfig;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConnectivityState {
    Unknown,
    Online,
    Offline,
    CaptiveOrFiltered,
}

#[derive(Clone, Debug)]
pub struct ConnectivitySnapshot {
    pub state: ConnectivityState,
    pub probe_url: String,
    pub interfaces: Vec<String>,
    pub last_error: Option<String>,
    /// Token of the newest spawned probe; completions carrying an older
    /// token are stale and must not overwrite a fresher result.
    #[cfg_attr(target_family = "wasm", allow(dead_code))]
    probe_generation: u64,
}

impl Default for ConnectivitySnapshot {
    fn default() -> Self {
        Self {
            state: ConnectivityState::Unknown,
            probe_url: "https://example.com".to_string(),
            interfaces: Vec::new(),
            last_error: None,
            probe_generation: 0,
        }
    }
}

impl Global for ConnectivitySnapshot {}

pub fn initialize(cx: &mut App) {
    cx.set_global(ConnectivitySnapshot::default());
}

pub fn snapshot(cx: &App) -> ConnectivitySnapshot {
    cx.try_global::<ConnectivitySnapshot>()
        .cloned()
        .unwrap_or_default()
}

#[cfg(not(target_family = "wasm"))]
pub fn check_now(cx: &mut App) {
    let probe_url = snapshot(cx).probe_url;
    // Degrade instead of panicking: init order or wasm shouldn't take down the UI.
    let Some((rt, client)) = crate::services::tokio_runtime::runtime_and_client(cx) else {
        cx.update_global::<ConnectivitySnapshot, _>(|next, _cx| {
            next.state = ConnectivityState::Unknown;
            next.last_error = Some("tokio runtime not installed; probe skipped".to_string());
        });
        tracing::warn!(
            target: "gpui_starter::connectivity",
            "tokio runtime global not set; connectivity probe skipped"
        );
        return;
    };

    let generation = cx.update_global::<ConnectivitySnapshot, _>(|next, _| {
        next.probe_generation += 1;
        next.probe_generation
    });

    cx.spawn(async move |cx| {
        let probe_handle = rt.spawn(async move {
            client
                .get(&probe_url)
                .timeout(std::time::Duration::from_secs(10))
                .send()
                .await
        });

        // NetworkInterface::show() performs blocking system calls; run it on a
        // tokio blocking thread so it never stalls the main GPUI thread.
        let interfaces_handle = rt.spawn_blocking(read_interfaces);

        // Cross-runtime await: a tokio worker's wake can race the executor's
        // park; poll with a short timer so completion never depends on that
        // wake alone. A finished handle resolves on first poll.
        let (result, interfaces) = loop {
            if probe_handle.is_finished() && interfaces_handle.is_finished() {
                let result = match probe_handle.await {
                    Ok(r) => r.map_err(|e| e.to_string()),
                    Err(e) => Err(format!("connectivity probe panicked: {e}")),
                };
                let interfaces = interfaces_handle.await.unwrap_or_else(|e| {
                    tracing::warn!(
                        target: "gpui_starter::connectivity",
                        error = %e,
                        "failed to read network interfaces"
                    );
                    Vec::new()
                });
                break (result, interfaces);
            }
            cx.background_executor()
                .timer(std::time::Duration::from_millis(25))
                .await;
        };

        cx.update(move |cx| {
            cx.update_global::<ConnectivitySnapshot, _>(|next, _cx| {
                if next.probe_generation != generation {
                    tracing::debug!(
                        target: "gpui_starter::connectivity",
                        "discarding stale connectivity probe result"
                    );
                    return;
                }
                next.interfaces = interfaces;
                match result {
                    Ok(response) if response.status().is_success() => {
                        next.state = ConnectivityState::Online;
                        next.last_error = None;
                    }
                    Ok(response) => {
                        next.state = ConnectivityState::CaptiveOrFiltered;
                        next.last_error = Some(format!("probe status {}", response.status()));
                    }
                    Err(err) => {
                        next.state = ConnectivityState::Offline;
                        next.last_error = Some(err.to_string());
                    }
                }
                tracing::info!(
                    target: "gpui_starter::connectivity",
                    state = ?next.state,
                    probe_url = %next.probe_url,
                    last_error = ?next.last_error,
                    interfaces = ?next.interfaces,
                    "connectivity probe completed"
                );
            });
        });
    })
    .detach();
}

#[cfg(not(target_family = "wasm"))]
fn read_interfaces() -> Vec<String> {
    network_interface::NetworkInterface::show()
        .map(|ifaces| {
            ifaces
                .into_iter()
                .map(|iface| format!("{}:{}", iface.name, iface.addr.len()))
                .collect()
        })
        .unwrap_or_default()
}

/// Wasm: the browser's reachability signal is `navigator.onLine` (listeners
/// installed by `platform::web`); no interface enumeration exists on the web.
#[cfg(target_family = "wasm")]
pub fn check_now(cx: &mut App) {
    let online = crate::platform::web::connectivity::navigator_online();
    cx.update_global::<ConnectivitySnapshot, _>(|next, _cx| {
        next.state = if online {
            ConnectivityState::Online
        } else {
            ConnectivityState::Offline
        };
        next.interfaces = Vec::new();
        next.last_error = if online {
            None
        } else {
            Some("browser reports navigator.onLine = false".to_string())
        };
    });
    tracing::info!(
        target: "gpui_starter::connectivity",
        online,
        "connectivity snapshot updated from navigator.onLine"
    );
}

#[cfg(test)]
#[path = "connectivity.test.rs"]
mod connectivity_test;
