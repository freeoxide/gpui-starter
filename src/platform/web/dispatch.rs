use std::sync::OnceLock;

use gpui_kit::App;

const LOG: &str = "gpui_starter::web::dispatch";

static QUEUE: OnceLock<flume::Sender<Box<dyn FnOnce(&mut App) + Send>>> = OnceLock::new();

pub fn install(cx: &mut App) {
    let (tx, rx) = flume::unbounded::<Box<dyn FnOnce(&mut App) + Send>>();
    let _ = QUEUE.set(tx);
    cx.spawn(async move |cx| {
        while let Ok(job) = rx.recv_async().await {
            cx.update(|cx| job(cx));
        }
    })
    .detach();
}

pub fn dispatch(job: impl FnOnce(&mut App) + Send + 'static) {
    match QUEUE.get() {
        Some(tx) => {
            let _ = tx.send(Box::new(job));
        }
        None => {
            tracing::warn!(
                target: LOG,
                "browser event dispatched before web::install; dropping job"
            );
        }
    }
}
