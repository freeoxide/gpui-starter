#[cfg(not(target_family = "wasm"))]
pub const RESTART_HANDOFF_ENV: &str = "GPUI_STARTER_RESTART_HANDOFF";

#[cfg(not(target_family = "wasm"))]
pub use native::{
    Preflight, SingleInstanceRuntime, initial_deep_link, install, preflight, shutdown,
};

#[cfg(all(test, not(target_family = "wasm")))]
pub(crate) use native::{
    AcquireOutcome, ForwardOutcome, MAX_LINE_BYTES, RUNTIME_DIR_ENV, acquire_instance_lock,
    append_forwarded_link, create_forwarder_listener, drain_forwarded_links,
    filesystem_socket_path, forward_deep_link, ipc_name, link_path_for_log, lock_file_path,
    queue_file_path, read_bounded_line, request_raise, resolve_ipc_name, retry_until_single,
    send_forwarded_link_via_ipc, start_forwarded_link_poller,
};

#[cfg(not(target_family = "wasm"))]
mod native {
    use std::{
        fs,
        io::{BufRead, BufReader, Read, Write},
        path::{Path, PathBuf},
        sync::{
            Arc,
            atomic::{AtomicBool, AtomicU64, Ordering},
        },
    };

    #[cfg(target_family = "unix")]
    use std::os::unix::fs::OpenOptionsExt as _;

    use gpui_kit::{App, Global};
    use interprocess::local_socket::{
        GenericFilePath, GenericNamespaced, Listener, ListenerOptions, Stream, prelude::*,
    };
    use single_instance::SingleInstance;
    use std::time::Duration;

    use crate::events::{self, AppEventKind};
    use crate::ipc::{
        ForwardedCommand, ForwardedRequest, ForwardedResponse,
        rpc::{decode_line, decode_request, encode_line},
    };

    const INSTANCE_NAME: &str = "com.gpui-starter.app.instance";
    const LOG: &str = "gpui_starter::single_instance";
    pub(crate) const MAX_LINE_BYTES: usize = 16 * 1024;
    const FORWARD_QUEUE_CAP: usize = 64;
    // why: Windows named pipes cannot set a read deadline and stay blocking.
    const IPC_READ_TIMEOUT: Duration = Duration::from_secs(3);
    pub(crate) const RUNTIME_DIR_ENV: &str = "GPUI_STARTER_SINGLE_INSTANCE_DIR";
    static NEXT_REQUEST_ID: AtomicU64 = AtomicU64::new(1);

    pub struct SingleInstanceRuntime {
        _instance: SingleInstance,
        ipc_name: Option<String>,
        queue_file: Option<PathBuf>,
        socket_path: Option<PathBuf>,
        ipc_running: Arc<AtomicBool>,
    }

    impl Drop for SingleInstanceRuntime {
        fn drop(&mut self) {
            self.ipc_running.store(false, Ordering::SeqCst);
            if let Some(ipc_name) = &self.ipc_name {
                let _ = send_forwarded_link_via_ipc(ipc_name, "__shutdown__");
            }
            if let Some(path) = &self.socket_path
                && path.exists()
            {
                let _ = fs::remove_file(path);
                tracing::debug!(target: LOG, path = %path.display(), "removed stale ipc socket on drop");
            }
        }
    }

    impl Global for SingleInstanceRuntime {}

    pub struct Preflight {
        pub should_start: bool,
        pub runtime: Option<SingleInstanceRuntime>,
        pub initial_deep_link: Option<String>,
    }

    pub(crate) enum AcquireOutcome<T> {
        Acquired(T),
        Busy,
        Failed,
    }

    const RESTART_LOCK_ATTEMPTS: u32 = 50;
    const RESTART_LOCK_INTERVAL: Duration = Duration::from_millis(100);

    pub(crate) fn retry_until_single<T>(
        mut acquire: impl FnMut() -> AcquireOutcome<T>,
        attempts: u32,
        interval: Duration,
    ) -> AcquireOutcome<T> {
        for attempt in 0..attempts {
            match acquire() {
                AcquireOutcome::Acquired(value) => {
                    if attempt > 0 {
                        tracing::info!(
                            target: LOG,
                            attempt,
                            "instance lock acquired after restart retry"
                        );
                    }
                    return AcquireOutcome::Acquired(value);
                }
                AcquireOutcome::Failed => return AcquireOutcome::Failed,
                AcquireOutcome::Busy => {}
            }
            if attempt + 1 < attempts {
                std::thread::sleep(interval);
            }
        }
        tracing::warn!(target: LOG, "instance lock never released by dying restart parent");
        AcquireOutcome::Busy
    }

    pub(crate) fn scheme_prefix() -> String {
        format!("{}://", crate::foundation::identity::APP_URL_SCHEME)
    }

    pub fn initial_deep_link(args: &[String]) -> Option<String> {
        let scheme = scheme_prefix();
        args.iter().find(|arg| arg.starts_with(&scheme)).cloned()
    }

    pub(crate) fn acquire_instance_lock(lock_name: &str) -> AcquireOutcome<SingleInstance> {
        match SingleInstance::new(lock_name) {
            Ok(instance) if instance.is_single() => AcquireOutcome::Acquired(instance),
            Ok(_) => AcquireOutcome::Busy,
            Err(err) => {
                eprintln!("single-instance init failed: {err}");
                AcquireOutcome::Failed
            }
        }
    }

    pub(crate) fn lock_file_path() -> Option<PathBuf> {
        queue_file_path()
            .map(|queue| queue.with_file_name(INSTANCE_NAME))
            .or_else(|| private_temp_dir().map(|dir| dir.join(INSTANCE_NAME)))
    }

    fn lock_name() -> Option<String> {
        if cfg!(target_os = "macos") || overridden_runtime_dir().is_some() {
            lock_file_path().map(|path| {
                if let Some(parent) = path.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                path.display().to_string()
            })
        } else {
            Some(INSTANCE_NAME.to_string())
        }
    }

    pub fn preflight() -> Preflight {
        // why: std::env::args() panics on a non-UTF-8 argv entry.
        let args: Vec<String> = std::env::args_os()
            .filter_map(|arg| arg.into_string().ok())
            .collect();
        let deep_link = initial_deep_link(&args);
        let ipc_name = ipc_name();
        let queue_file = queue_file_path();

        let acquire = || match lock_name() {
            Some(name) => acquire_instance_lock(&name),
            None => AcquireOutcome::Failed,
        };
        let outcome = if std::env::var_os(super::RESTART_HANDOFF_ENV).is_some() {
            retry_until_single(acquire, RESTART_LOCK_ATTEMPTS, RESTART_LOCK_INTERVAL)
        } else {
            acquire()
        };

        match outcome {
            AcquireOutcome::Failed => Preflight {
                should_start: true,
                runtime: None,
                initial_deep_link: deep_link,
            },
            AcquireOutcome::Acquired(instance) => {
                #[cfg(target_os = "macos")]
                let _ = fs::remove_file(INSTANCE_NAME);
                if let Some(path) = &queue_file
                    && let Some(parent) = path.parent()
                {
                    let _ = fs::create_dir_all(parent);
                }
                let socket_path = filesystem_socket_path(ipc_name.as_deref());
                if let Some(path) = &socket_path
                    && path.exists()
                    && !is_socket_live(ipc_name.as_deref())
                {
                    let _ = fs::remove_file(path);
                    tracing::warn!(
                        target: LOG,
                        path = %path.display(),
                        "removed stale ipc socket before startup"
                    );
                }
                Preflight {
                    should_start: true,
                    runtime: Some(SingleInstanceRuntime {
                        _instance: instance,
                        ipc_name,
                        queue_file,
                        socket_path,
                        ipc_running: Arc::new(AtomicBool::new(true)),
                    }),
                    initial_deep_link: deep_link,
                }
            }
            AcquireOutcome::Busy => {
                if let Some(link) = deep_link.as_deref() {
                    forward_deep_link(ipc_name.as_deref(), queue_file.as_deref(), link);
                }
                if let Some(name) = ipc_name.as_deref() {
                    request_raise(name);
                }
                Preflight {
                    should_start: false,
                    runtime: None,
                    initial_deep_link: None,
                }
            }
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) enum ForwardOutcome {
        Sent,
        Queued,
        Dropped,
    }

    pub(crate) fn forward_deep_link(
        ipc_name: Option<&str>,
        queue: Option<&Path>,
        link: &str,
    ) -> ForwardOutcome {
        match ipc_name.map(|name| send_forwarded_link_via_ipc(name, link)) {
            Some(Ok(())) => ForwardOutcome::Sent,
            Some(Err(err)) => {
                tracing::warn!(
                    target: LOG,
                    error = %err,
                    "ipc forward failed; falling back to queue file"
                );
                match queue {
                    Some(queue) => {
                        append_forwarded_link(queue, link);
                        ForwardOutcome::Queued
                    }
                    None => ForwardOutcome::Dropped,
                }
            }
            None => {
                tracing::warn!(
                    target: LOG,
                    link = %truncate_for_log(link),
                    "no safe ipc socket path available; deep link dropped"
                );
                ForwardOutcome::Dropped
            }
        }
    }

    pub fn install(runtime: SingleInstanceRuntime, cx: &mut App) {
        crate::capabilities::set(
            crate::capabilities::Capability::SINGLE_INSTANCE,
            crate::capabilities::CapabilityStatus::supported_enabled(),
            cx,
        );
        crate::capabilities::set(
            crate::capabilities::Capability::SECOND_INSTANCE_FORWARDING,
            crate::capabilities::CapabilityStatus::supported_enabled(),
            cx,
        );
        let queue_file = runtime.queue_file.clone();
        let ipc_name = runtime.ipc_name.clone();
        let ipc_running = runtime.ipc_running.clone();
        cx.set_global(runtime);
        if !start_ipc_forwarder(ipc_name, ipc_running, cx) {
            crate::capabilities::set(
                crate::capabilities::Capability::SECOND_INSTANCE_FORWARDING,
                crate::capabilities::CapabilityStatus {
                    supported: true,
                    enabled: true,
                    degraded: true,
                    reason: Some(
                        "ipc forwarding unavailable; queue-file fallback only when app dirs exist"
                            .into(),
                    ),
                    last_error: Some("failed to initialize local-socket listener".into()),
                },
                cx,
            );
        }
        start_forwarded_link_poller(queue_file, cx);
    }

    pub fn shutdown(cx: &mut App) {
        if let Some(runtime) = cx.try_global::<SingleInstanceRuntime>() {
            runtime.ipc_running.store(false, Ordering::SeqCst);
            if let Some(ipc_name) = &runtime.ipc_name {
                let _ = send_forwarded_link_via_ipc(ipc_name, "__shutdown__");
            }
        }
    }

    pub(crate) fn link_path_for_log(link: &str) -> &str {
        link.split('?').next().unwrap_or(link)
    }

    pub(crate) fn start_forwarded_link_poller(queue_file: Option<PathBuf>, cx: &mut App) {
        let Some(queue_file) = queue_file else {
            tracing::info!(target: LOG, "no app dirs; queue-file fallback disabled");
            return;
        };
        tracing::info!(target: LOG, queue = %queue_file.display(), "starting deep-link forwarder poller");
        let bg = cx.background_executor().clone();
        let timers = bg.clone();
        let (tx, rx) = flume::bounded::<Vec<String>>(1);
        bg.spawn(async move {
            loop {
                timers.timer(Duration::from_millis(450)).await;
                if tx.is_disconnected() {
                    break;
                }
                let links = drain_forwarded_links(&queue_file);
                if !links.is_empty() && tx.send_async(links).await.is_err() {
                    break;
                }
            }
        })
        .detach();
        cx.spawn(async move |cx| {
            while let Ok(links) = rx.recv_async().await {
                cx.update(move |cx| {
                    for link in links {
                        tracing::info!(
                            target: LOG,
                            path = link_path_for_log(&link),
                            "received forwarded deep-link payload"
                        );
                        events::emit(AppEventKind::DeepLinkReceived(link), cx);
                    }
                });
            }
        })
        .detach();
    }

    pub(crate) fn create_forwarder_listener(ipc_name: &str) -> Option<Listener> {
        let try_bind = || -> std::io::Result<Listener> {
            let name = resolve_ipc_name(ipc_name)?;
            ListenerOptions::new().name(name).create_sync()
        };
        match try_bind() {
            Ok(listener) => Some(listener),
            Err(err) if err.kind() == std::io::ErrorKind::AddrInUse => {
                if is_socket_live(Some(ipc_name)) {
                    tracing::error!(
                        target: LOG,
                        error = %err,
                        "ipc socket owned by a live instance; forwarding degraded"
                    );
                    return None;
                }
                if !Path::new(ipc_name).is_absolute() || fs::remove_file(ipc_name).is_err() {
                    tracing::error!(
                        target: LOG,
                        error = %err,
                        "stale ipc socket not recoverable; forwarding degraded"
                    );
                    return None;
                }
                tracing::warn!(
                    target: LOG,
                    path = ipc_name,
                    "removed stale ipc socket left by a crashed run; retrying bind"
                );
                match try_bind() {
                    Ok(listener) => Some(listener),
                    Err(retry) => {
                        tracing::error!(
                            target: LOG,
                            error = %retry,
                            "ipc listener retry failed; forwarding degraded"
                        );
                        None
                    }
                }
            }
            Err(err) => {
                tracing::error!(target: LOG, error = %err, "failed to create ipc listener");
                None
            }
        }
    }

    fn start_ipc_forwarder(
        ipc_name: Option<String>,
        ipc_running: Arc<AtomicBool>,
        cx: &mut App,
    ) -> bool {
        let Some(ipc_name) = ipc_name else {
            tracing::warn!(target: LOG, "no safe socket path; ipc forwarding disabled");
            return false;
        };
        let Some(listener) = create_forwarder_listener(&ipc_name) else {
            return false;
        };
        let (tx, rx) = flume::bounded::<ForwardedPayload>(FORWARD_QUEUE_CAP);
        let thread = std::thread::Builder::new()
            .name("gpui-ipc-forwarder".to_string())
            .spawn(move || {
                tracing::info!(target: LOG, ipc = %ipc_name, "starting ipc deep-link listener");

                for conn in listener.incoming() {
                    if !ipc_running.load(Ordering::SeqCst) {
                        break;
                    }
                    let Ok(mut conn) = conn else {
                        continue;
                    };
                    if !peer_is_same_user(&conn) {
                        tracing::warn!(target: LOG, "ipc client failed same-user check; dropped");
                        continue;
                    }
                    if let Err(err) = conn.set_recv_timeout(Some(IPC_READ_TIMEOUT))
                        && err.kind() != std::io::ErrorKind::Unsupported
                    {
                        tracing::warn!(target: LOG, error = %err, "cannot set ipc read timeout; client dropped");
                        continue;
                    }
                    let trimmed = match read_bounded_line(&conn) {
                        Ok(Some(line)) => line,
                        Ok(None) => continue,
                        Err(err) => {
                            tracing::warn!(target: LOG, error = %err, "ipc client stalled or errored; dropped");
                            continue;
                        }
                    };
                    if trimmed.is_empty() || trimmed == "__shutdown__" {
                        continue;
                    }
                    if let Some(req) = decode_request(&trimmed) {
                        let id = req.id;
                        let accepted = tx.try_send(ForwardedPayload::Request(req)).is_ok();
                        let resp = if accepted {
                            ForwardedResponse::ok(id)
                        } else {
                            ForwardedResponse::error(id, "primary instance is busy; retry")
                        };
                        if let Ok(encoded) = encode_line(&resp) {
                            let _ = conn.write_all(encoded.as_bytes());
                        }
                    } else if trimmed.starts_with(&scheme_prefix()) {
                        if let Err(flume::TrySendError::Full(ForwardedPayload::DeepLink(link))) =
                            tx.try_send(ForwardedPayload::DeepLink(trimmed))
                        {
                            tracing::warn!(
                                target: LOG,
                                link = %truncate_for_log(&link),
                                "forward queue full; dropped legacy deep link"
                            );
                        }
                    } else {
                        tracing::debug!(
                            target: LOG,
                            line = %trimmed,
                            "ignoring unrecognized ipc line"
                        );
                    }
                }
            });

        if thread.is_err() {
            return false;
        }

        cx.spawn(async move |cx| {
            loop {
                let payload = match rx.recv_async().await {
                    Ok(payload) => payload,
                    Err(_) => break,
                };
                cx.update(move |cx| match payload {
                    ForwardedPayload::Request(req) => {
                        tracing::info!(
                            target: LOG,
                            id = req.id,
                            command = req.command.label(),
                            "received forwarded ipc command"
                        );
                        events::emit(AppEventKind::RemoteCommand(req.command), cx);
                    }
                    ForwardedPayload::DeepLink(link) => {
                        tracing::info!(
                            target: LOG,
                            path = link_path_for_log(&link),
                            "received forwarded deep-link payload via ipc"
                        );
                        events::emit(AppEventKind::DeepLinkReceived(link), cx);
                    }
                });
            }
        })
        .detach();

        true
    }

    enum ForwardedPayload {
        Request(ForwardedRequest),
        DeepLink(String),
    }

    #[cfg(target_family = "unix")]
    fn peer_is_same_user(conn: &Stream) -> bool {
        conn.peer_creds()
            .ok()
            .and_then(|creds| creds.euid())
            .is_some_and(|euid| euid == unsafe { libc::geteuid() })
    }

    #[cfg(not(target_family = "unix"))]
    fn peer_is_same_user(_conn: &Stream) -> bool {
        true
    }

    pub(crate) fn read_bounded_line(conn: &Stream) -> std::io::Result<Option<String>> {
        let mut reader = BufReader::new(conn);
        let mut line = String::new();
        let mut limited = (&mut reader).take(MAX_LINE_BYTES as u64 + 1);
        match limited.read_line(&mut line) {
            Ok(n) if n > 0 && line.ends_with('\n') => Ok(Some(line.trim().to_string())),
            Ok(_) => Ok(None),
            Err(err) => Err(err),
        }
    }

    pub(crate) fn append_forwarded_link(path: &Path, link: &str) {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }

        let mut options = fs::OpenOptions::new();
        options.create(true).append(true);
        #[cfg(target_family = "unix")]
        options.mode(0o600);

        match options.open(path) {
            Ok(mut file) => {
                let _ = writeln!(file, "{link}");
            }
            Err(err) => {
                eprintln!("failed forwarding deep-link to primary instance: {err}");
            }
        }
    }

    fn connect_verified(ipc_name: &str) -> Result<Stream, std::io::Error> {
        let name = resolve_ipc_name(ipc_name)?;
        let stream = Stream::connect(name)?;
        if !peer_is_same_user(&stream) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "ipc listener failed the same-user check",
            ));
        }
        Ok(stream)
    }

    pub(crate) fn send_forwarded_link_via_ipc(
        ipc_name: &str,
        link: &str,
    ) -> Result<(), std::io::Error> {
        let mut stream = connect_verified(ipc_name)?;
        writeln!(stream, "{link}")
    }

    pub(crate) fn request_raise(ipc_name: &str) -> bool {
        let mut stream = match connect_verified(ipc_name) {
            Ok(stream) => stream,
            Err(err) => {
                tracing::warn!(target: LOG, error = %err, "cannot reach the primary to raise its window");
                return false;
            }
        };
        let id = NEXT_REQUEST_ID.fetch_add(1, Ordering::Relaxed);
        let request = ForwardedRequest::new(id, ForwardedCommand::ShowWindow);
        let Ok(frame) = encode_line(&request) else {
            return false;
        };
        if let Err(err) = stream.write_all(frame.as_bytes()) {
            tracing::warn!(target: LOG, error = %err, "raise request write failed");
            return false;
        }
        let _ = stream.set_recv_timeout(Some(IPC_READ_TIMEOUT));
        let ack = match read_bounded_line(&stream) {
            Ok(Some(line)) => decode_line::<ForwardedResponse>(&line).ok().flatten(),
            Ok(None) => None,
            Err(err) => {
                tracing::warn!(target: LOG, error = %err, "no raise ack before the deadline");
                return false;
            }
        };
        match ack {
            Some(resp) if resp.id == id && resp.ok => true,
            Some(resp) => {
                tracing::warn!(
                    target: LOG,
                    error = resp.error.as_deref().unwrap_or("unknown"),
                    "primary refused the raise request"
                );
                false
            }
            None => {
                tracing::warn!(target: LOG, "primary closed without a raise ack");
                false
            }
        }
    }

    pub(crate) fn drain_forwarded_links(path: &Path) -> Vec<String> {
        if fs::symlink_metadata(path).is_err() {
            return Vec::new();
        }
        let drained = path.with_extension("drained");
        // why: Windows rename refuses an existing target, so a crashed run's leftover would wedge every drain.
        let _ = fs::remove_file(&drained);
        if fs::rename(path, &drained).is_err() {
            return Vec::new();
        }
        let content = fs::read_to_string(&drained).unwrap_or_default();
        let _ = fs::remove_file(&drained);
        content
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(ToString::to_string)
            .collect()
    }

    fn overridden_runtime_dir() -> Option<PathBuf> {
        std::env::var_os(RUNTIME_DIR_ENV).map(PathBuf::from)
    }

    pub(crate) fn queue_file_path() -> Option<PathBuf> {
        if let Some(dir) = overridden_runtime_dir() {
            return Some(dir.join("runtime").join("forwarded-deep-links.queue"));
        }
        crate::platform::filesystem::paths::project_dirs().map(|dirs| {
            dirs.cache_dir()
                .join("runtime")
                .join("forwarded-deep-links.queue")
        })
    }

    pub(crate) fn resolve_ipc_name<'a>(
        ipc_name: &'a str,
    ) -> std::io::Result<interprocess::local_socket::Name<'a>> {
        if GenericNamespaced::is_supported() && !Path::new(ipc_name).is_absolute() {
            ipc_name.to_ns_name::<GenericNamespaced>()
        } else {
            ipc_name.to_fs_name::<GenericFilePath>()
        }
    }

    pub(crate) fn ipc_name() -> Option<String> {
        if overridden_runtime_dir().is_some() {
            return queue_file_path()
                .map(|queue| queue.with_extension("sock").display().to_string());
        }
        // why: interprocess maps namespaced names to a shared /tmp file on macOS, and a crash leaves it behind.
        if cfg!(target_os = "macos") {
            return private_temp_dir().map(|dir| dir.join("forwarder.sock").display().to_string());
        }
        Some("com.gpui-starter.app.forwarder".to_string())
    }

    fn private_temp_dir() -> Option<PathBuf> {
        #[cfg(target_family = "unix")]
        let stem = format!("gpui-starter-{}", unsafe { libc::geteuid() });
        #[cfg(not(target_family = "unix"))]
        let stem = "gpui-starter-runtime".to_string();
        let dir = std::env::temp_dir().join(stem);

        #[cfg(target_family = "unix")]
        let created = {
            use std::os::unix::fs::DirBuilderExt as _;
            fs::DirBuilder::new().mode(0o700).create(&dir)
        };
        #[cfg(not(target_family = "unix"))]
        let created = fs::DirBuilder::new().create(&dir);

        match created {
            Ok(()) => Some(dir),
            Err(err)
                if err.kind() == std::io::ErrorKind::AlreadyExists
                    && runtime_dir_is_app_owned(&dir) =>
            {
                Some(dir)
            }
            Err(err) => {
                tracing::warn!(
                    target: LOG,
                    path = %dir.display(),
                    error = %err,
                    "unusable or unsafe temp runtime dir; ipc forwarding disabled"
                );
                None
            }
        }
    }

    #[cfg(target_family = "unix")]
    fn runtime_dir_is_app_owned(dir: &std::path::Path) -> bool {
        use std::os::unix::fs::MetadataExt as _;
        match fs::symlink_metadata(dir) {
            Ok(meta) => {
                meta.is_dir()
                    && meta.uid() == unsafe { libc::geteuid() }
                    && meta.mode() & 0o022 == 0
            }
            Err(_) => false,
        }
    }

    #[cfg(not(target_family = "unix"))]
    fn runtime_dir_is_app_owned(_dir: &std::path::Path) -> bool {
        true
    }

    fn truncate_for_log(payload: &str) -> String {
        payload.chars().take(128).collect()
    }

    pub(crate) fn filesystem_socket_path(ipc_name: Option<&str>) -> Option<PathBuf> {
        ipc_name
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    }

    fn is_socket_live(ipc_name: Option<&str>) -> bool {
        match ipc_name.map(resolve_ipc_name).transpose() {
            Ok(Some(name)) => Stream::connect(name).is_ok(),
            _ => false,
        }
    }
}

#[cfg(target_family = "wasm")]
mod wasm {
    use gpui_kit::{App, Global};

    pub struct SingleInstanceRuntime;

    impl Global for SingleInstanceRuntime {}

    pub struct Preflight {
        pub should_start: bool,
        pub runtime: Option<SingleInstanceRuntime>,
        pub initial_deep_link: Option<String>,
    }

    pub fn preflight() -> Preflight {
        Preflight {
            should_start: true,
            runtime: Some(SingleInstanceRuntime),
            initial_deep_link: None,
        }
    }

    pub fn install(_runtime: SingleInstanceRuntime, cx: &mut App) {
        let status = crate::capabilities::CapabilityStatus {
            supported: false,
            enabled: false,
            degraded: false,
            reason: Some("single-instance locking unavailable on wasm".into()),
            last_error: None,
        };
        crate::capabilities::set(
            crate::capabilities::Capability::SINGLE_INSTANCE,
            status.clone(),
            cx,
        );
        crate::capabilities::set(
            crate::capabilities::Capability::SECOND_INSTANCE_FORWARDING,
            status,
            cx,
        );
    }

    pub fn shutdown(_cx: &mut App) {}
}

#[cfg(target_family = "wasm")]
pub use wasm::{Preflight, SingleInstanceRuntime, install, preflight, shutdown};

#[cfg(test)]
#[path = "single_instance.test.rs"]
mod single_instance_test;
