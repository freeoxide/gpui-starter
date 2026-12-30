use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::{Router, routing::get};
use collab_protocol::{
    Board, Change, ClientId, CursorMsg, Peer, PeerLeaveMsg, SnapshotMsg, WireOp,
};
use socketioxide::{
    SocketIo,
    extract::{Data, SocketRef},
};

#[derive(Default)]
struct ServerState {
    board: Board,
    peers: HashMap<ClientId, Peer>,
    sockets: HashMap<String, ClientId>,
}

fn warn_if_unsent<E: std::fmt::Display>(event: &str, sent: Result<(), E>) {
    if let Err(error) = sent {
        tracing::warn!(event, %error, "could not send to every peer");
    }
}

pub(crate) fn build_router() -> Router {
    let (layer, io) = SocketIo::new_layer();
    let shared = Arc::new(Mutex::new(ServerState::default()));

    io.ns("/", move |s: SocketRef, Data(hello): Data<Peer>| {
        let shared = shared.clone();
        async move {
            let snapshot = {
                let mut guard = shared.lock().unwrap();
                if guard
                    .peers
                    .get(&hello.id)
                    .is_some_and(|existing| *existing != hello)
                {
                    tracing::warn!(id = hello.id, "rejecting duplicate peer id");
                    s.disconnect().ok();
                    return;
                }
                guard.peers.insert(hello.id, hello.clone());
                guard.sockets.insert(s.id.to_string(), hello.id);
                SnapshotMsg {
                    peers: guard.peers.values().cloned().collect(),
                    shapes: guard.board.shapes().cloned().collect(),
                    tombstones: guard.board.tombstones().collect(),
                }
            };
            warn_if_unsent("snapshot", s.emit("snapshot", &snapshot));
            warn_if_unsent("peer_join", s.broadcast().emit("peer_join", &hello).await);

            let op_state = shared.clone();
            s.on("op", move |s: SocketRef, Data(op): Data<WireOp>| {
                let shared = op_state.clone();
                async move {
                    let change = match &op {
                        WireOp::Add { shape, .. } | WireOp::Update { shape, .. } => {
                            Change::Put(shape.clone())
                        }
                        WireOp::Delete { .. } => Change::Remove,
                    };
                    let accepted = {
                        let mut guard = shared.lock().unwrap();
                        guard.board.observe(op.version());
                        guard.board.integrate(op.key(), op.version(), change)
                    };
                    if accepted {
                        warn_if_unsent("op", s.broadcast().emit("op", &op).await);
                    }
                }
            });

            s.on(
                "cursor",
                |s: SocketRef, Data(cursor): Data<CursorMsg>| async move {
                    s.broadcast().emit("cursor", &cursor).await.ok();
                },
            );

            let disconnect_state = shared.clone();
            s.on_disconnect(move |s: SocketRef| {
                let shared = disconnect_state.clone();
                async move {
                    let left = {
                        let mut guard = shared.lock().unwrap();
                        let Some(origin) = guard.sockets.remove(&s.id.to_string()) else {
                            return;
                        };
                        // why: a Socket.IO client can reconnect on a new socket before the server sees the old one close.
                        if guard.sockets.values().any(|&id| id == origin) {
                            return;
                        }
                        guard.peers.remove(&origin)
                    };
                    if let Some(peer) = left {
                        tracing::info!(peer = %peer.name, "peer left");
                        let leave = PeerLeaveMsg { id: peer.id };
                        warn_if_unsent(
                            "peer_leave",
                            s.broadcast().emit("peer_leave", &leave).await,
                        );
                    }
                }
            });
        }
    });

    Router::new()
        .route("/healthz", get(|| async { "ok" }))
        .layer(layer)
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let port = std::env::var("COLLAB_PORT").unwrap_or_else(|_| "3001".into());
    let host = std::env::var("COLLAB_HOST").unwrap_or_else(|_| "127.0.0.1".into());
    let listener = tokio::net::TcpListener::bind(format!("{host}:{port}"))
        .await
        .expect("bind collab-server port");
    tracing::info!(host, port, "collab-server listening");
    let router = build_router();
    axum::serve(listener, router)
        .await
        .expect("collab-server serve");
}

#[cfg(test)]
#[path = "main.test.rs"]
mod main_test;
