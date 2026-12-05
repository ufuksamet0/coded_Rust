use crate::{CodedError, ErrorCode, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SseEvent {
    pub event: Option<String>,
    pub data: String,
}

/// Byte buffering preserves UTF-8 scalars split across network chunks. The bound
/// prevents an unterminated or malicious server event from consuming unlimited memory.
#[derive(Default)]
pub struct SseDecoder {
    buffer: Vec<u8>,
}
const MAX_EVENT_BYTES: usize = 4 * 1024 * 1024;

impl SseDecoder {
    pub fn push(&mut self, bytes: &[u8]) -> Result<Vec<SseEvent>> {
        // Individual reads and pending frames are bounded independently.
        if bytes.len() > MAX_EVENT_BYTES {
            return Err(CodedError::new(
                ErrorCode::Provider,
                "Provider stream chunk exceeds the safety limit.",
            ));
        }
        self.buffer.extend_from_slice(bytes);
        let mut out = Vec::new();
        loop {
            let lf = self
                .buffer
                .windows(2)
                .position(|w| w == b"\n\n")
                .map(|i| (i, 2));
            let crlf = self
                .buffer
                .windows(4)
                .position(|w| w == b"\r\n\r\n")
                .map(|i| (i, 4));
            let boundary = match (lf, crlf) {
                (Some(a), Some(b)) => Some(if a.0 < b.0 { a } else { b }),
                (Some(a), None) | (None, Some(a)) => Some(a),
                _ => None,
            };
            let Some((index, length)) = boundary else {
                break;
            };
            if index > MAX_EVENT_BYTES {
                return Err(CodedError::new(
                    ErrorCode::Provider,
                    "Provider event exceeds the safety limit.",
                ));
            }
            if let Some(event) = parse(&self.buffer[..index]) {
                out.push(event);
            }
            self.buffer.drain(..index + length);
        }
        if self.buffer.len() > MAX_EVENT_BYTES {
            return Err(CodedError::new(
                ErrorCode::Provider,
                "Provider event exceeds the safety limit.",
            ));
        }
        Ok(out)
    }
    pub fn finish(&mut self) -> Option<SseEvent> {
        let result = parse(&self.buffer);
        self.buffer.clear();
        result
    }
}

fn parse(bytes: &[u8]) -> Option<SseEvent> {
    let raw = String::from_utf8_lossy(bytes);
    let mut event = None;
    let mut data = Vec::new();
    for line in raw.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)) {
        if let Some(value) = line.strip_prefix("event:") {
            event = Some(value.trim().into());
        } else if let Some(value) = line.strip_prefix("data:") {
            data.push(value.strip_prefix(' ').unwrap_or(value));
        }
    }
    (!data.is_empty()).then(|| SseEvent {
        event,
        data: data.join("\n"),
    })
}
