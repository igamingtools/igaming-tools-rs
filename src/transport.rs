//! The HTTP layer, kept behind a trait so tests can run without a network.

use std::time::Duration;

/// A raw HTTP answer: status, reason phrase and body text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawResponse {
    pub status: u16,
    pub reason: String,
    pub body: String,
}

/// Sends one GET request. Any status, including 4xx and 5xx, is an `Ok`;
/// `Err` means the request did not complete, worded without the request headers.
pub trait Transport: Send + Sync {
    fn get(&self, url: &str, headers: &[(&str, &str)]) -> Result<RawResponse, String>;
}

/// The default transport: a blocking `ureq` agent with rustls.
pub struct UreqTransport {
    agent: ureq::Agent,
}

impl UreqTransport {
    pub fn new() -> Self {
        let agent = ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(10))
            .timeout(Duration::from_secs(30))
            .build();
        Self { agent }
    }
}

impl Default for UreqTransport {
    fn default() -> Self {
        Self::new()
    }
}

impl Transport for UreqTransport {
    fn get(&self, url: &str, headers: &[(&str, &str)]) -> Result<RawResponse, String> {
        let mut request = self.agent.get(url);
        for (name, value) in headers {
            request = request.set(name, value);
        }
        let response = match request.call() {
            Ok(r) => r,
            Err(ureq::Error::Status(_, r)) => r,
            // The transport error kind only: its text may carry the URL, never the headers.
            Err(ureq::Error::Transport(t)) => return Err(t.kind().to_string()),
        };
        let status = response.status();
        let reason = response.status_text().to_string();
        let body = response
            .into_string()
            .map_err(|e| format!("reading the answer failed: {e}"))?;
        Ok(RawResponse {
            status,
            reason,
            body,
        })
    }
}
