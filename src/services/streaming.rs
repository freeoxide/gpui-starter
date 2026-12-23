use flume::Receiver;
use futures_util::Stream;
use gpui_kit::{App, AsyncApp, Context, Task, WeakEntity};

const CHANNEL_CAPACITY: usize = 1024;

pub fn spawn_token_stream<S, E>(cx: &App, stream: S) -> (Task<()>, Receiver<String>)
where
    S: Stream<Item = Result<String, E>> + Send + 'static,
    E: std::fmt::Display + Send + 'static,
{
    let (tx, rx) = flume::bounded::<String>(CHANNEL_CAPACITY);

    let pump = async move {
        use futures_util::StreamExt as _;
        let mut stream = std::pin::pin!(stream);
        while let Some(item) = stream.next().await {
            match item {
                Ok(token) => {
                    if tx.send_async(token).await.is_err() {
                        break;
                    }
                }
                Err(err) => {
                    tracing::warn!(
                        target: "gpui_starter::streaming",
                        error = %err,
                        "token stream produced an error; terminating"
                    );
                    let _ = tx.send_async(err.to_string()).await;
                    break;
                }
            }
        }
    };

    (producer_task(cx, pump), rx)
}

pub fn spawn_token_poller<T, F>(
    rx: Receiver<String>,
    weak: WeakEntity<T>,
    cx: &mut Context<T>,
    mut on_token: F,
) -> Task<()>
where
    T: 'static,
    F: FnMut(&mut T, &str) + Send + 'static,
{
    cx.spawn(async move |_this: WeakEntity<T>, cx: &mut AsyncApp| {
        while let Ok(token) = rx.recv_async().await {
            let _ = cx.update(|cx: &mut App| {
                if let Some(this) = weak.upgrade() {
                    let _ = this.update(cx, |this, cx| {
                        on_token(this, &token);
                        cx.notify();
                    });
                }
            });
        }
        let _ = cx.update(|cx: &mut App| {
            if let Some(this) = weak.upgrade() {
                let _ = this.update(cx, |_, cx| {
                    cx.notify();
                });
            }
        });
    })
}

fn producer_task(cx: &App, pump: impl Future<Output = ()> + Send + 'static) -> Task<()> {
    #[cfg(not(target_family = "wasm"))]
    {
        let runtime = cx
            .try_global::<crate::services::tokio_runtime::TokioRuntimeGlobal>()
            .map(|g| g.0.runtime.clone());
        cx.spawn(async move |_cx: &mut AsyncApp| {
            let Some(runtime) = runtime else {
                tracing::warn!(
                    target: "gpui_starter::streaming",
                    "TokioRuntimeGlobal not set; token stream cannot start"
                );
                return;
            };
            runtime.spawn(pump).await.ok();
        })
    }

    #[cfg(target_family = "wasm")]
    cx.spawn(async move |_cx: &mut AsyncApp| pump.await)
}
