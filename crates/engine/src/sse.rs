//! Minimal server-sent-events line parser for OpenAI-style streams.
//!
//! OpenAI-compatible servers send one JSON document per `data:` line, so each
//! `data:` line is treated as one event. Comment lines (starting with `:`,
//! used by OpenRouter as keep-alives) and other fields are skipped.

#[derive(Default)]
pub(crate) struct SseParser {
    buffer: Vec<u8>,
}

impl SseParser {
    /// Appends bytes read from the response body.
    pub(crate) fn push(&mut self, bytes: &[u8]) {
        self.buffer.extend_from_slice(bytes);
    }

    /// Returns the payload of the next complete `data:` line, if any.
    pub(crate) fn next_data(&mut self) -> Option<String> {
        loop {
            let newline = self.buffer.iter().position(|b| *b == b'\n')?;
            let line: Vec<u8> = self.buffer.drain(..=newline).collect();
            let line = String::from_utf8_lossy(&line);
            let line = line.trim_end_matches(['\n', '\r']);
            if let Some(data) = line.strip_prefix("data:") {
                return Some(data.trim_start().to_owned());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_events_across_reads() {
        let mut p = SseParser::default();
        p.push(b": keep-alive\n\ndata: {\"a\"");
        assert_eq!(p.next_data(), None);
        p.push(b":1}\r\n\r\ndata:[DONE]\n\nevent: x\n");
        assert_eq!(p.next_data().as_deref(), Some("{\"a\":1}"));
        assert_eq!(p.next_data().as_deref(), Some("[DONE]"));
        assert_eq!(p.next_data(), None);
    }
}
