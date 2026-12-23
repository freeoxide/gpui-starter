use serde::de::DeserializeOwned;

use super::command::ForwardedRequest;

const LOG: &str = "gpui_starter::ipc::rpc";

pub fn encode_line<T: serde::Serialize>(value: &T) -> Result<String, serde_json::Error> {
    let mut line = serde_json::to_string(value)?;
    line.push('\n');
    Ok(line)
}

pub(crate) fn decode_line<T: DeserializeOwned>(line: &str) -> Result<Option<T>, serde_json::Error> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    serde_json::from_str(trimmed).map(Some)
}

pub fn decode_request(line: &str) -> Option<ForwardedRequest> {
    match decode_line::<ForwardedRequest>(line) {
        Ok(Some(req)) => Some(req),
        Ok(None) => None,
        Err(err) => {
            tracing::warn!(
                target: LOG,
                error = %err,
                line = line.trim(),
                "failed to decode ipc request line"
            );
            None
        }
    }
}
