use std::path::Path;

use crate::foundation::identity::APP_URL_SCHEME;
use crate::platform::toast_identity::same_path;

const LOG: &str = "gpui_starter::deep_link_registration";

pub fn ensure_deep_link_registered() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|err| format!("current_exe: {err}"))?;
    let command = format!("\"{}\" \"%1\"", exe.display());

    let scheme = windows_registry::CURRENT_USER
        .create(format!("Software\\Classes\\{APP_URL_SCHEME}"))
        .map_err(|err| format!("create scheme key: {err}"))?;
    // why: RegCreateKeyExW creates one key level per call.
    let command_key = scheme
        .create("shell")
        .and_then(|shell| shell.create("open"))
        .and_then(|open| open.create("command"))
        .map_err(|err| format!("create command key: {err}"))?;

    if let Ok(existing) = command_key.get_string("")
        && command_matches(&existing, &exe)
    {
        tracing::debug!(target: LOG, "deep-link registration already current");
        return Ok(());
    }

    // why: Windows treats a key as a protocol handler only when it has a URL Protocol value.
    scheme
        .set_string("", "URL:GPUI Starter")
        .and_then(|()| scheme.set_string("URL Protocol", ""))
        .and_then(|()| command_key.set_string("", &command))
        .map_err(|err| format!("write scheme values: {err}"))?;
    tracing::info!(target: LOG, command = %command, "deep-link scheme registered for the current exe");
    Ok(())
}

fn command_matches(command: &str, exe: &Path) -> bool {
    let Some((quoted_path, tail)) = command
        .strip_prefix('"')
        .and_then(|rest| rest.split_once('"'))
    else {
        return false;
    };
    tail == " \"%1\"" && same_path(Path::new(quoted_path), exe)
}

#[cfg(test)]
#[path = "deep_link_registration.test.rs"]
mod deep_link_registration_test;
