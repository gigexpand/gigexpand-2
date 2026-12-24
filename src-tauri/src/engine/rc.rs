//! Minimal client for rclone's Remote-Control (rc) HTTP API on localhost.

use serde_json::{json, Value};
use std::time::Duration;

#[derive(Debug, thiserror::Error)]
pub enum RcError {
    #[error("rc request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("rc call {method} returned HTTP {status}: {body}")]
    Status {
        method: String,
        status: u16,
        body: String,
    },
}

/// Client bound to one engine session (address + credentials).
#[derive(Clone)]
pub struct RcClient {
    base_url: String,
    user: String,
    pass: String,
    http: reqwest::Client,
}

impl std::fmt::Debug for RcClient {
    // Never print the password.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RcClient")
            .field("base_url", &self.base_url)
            .field("user", &self.user)
            .finish_non_exhaustive()
    }
}

impl RcClient {
    pub fn new(port: u16, user: String, pass: String) -> Self {
        let http = reqwest::Client::builder()
            // Never route loopback traffic through a system proxy.
            .no_proxy()
            .build()
            .expect("reqwest client without TLS or proxy always builds");
        Self {
            base_url: format!("http://127.0.0.1:{port}/"),
            user,
            pass,
            http,
        }
    }

    /// Address shown to the user. Contains no credentials.
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Calls an rc method with JSON parameters.
    pub async fn call(
        &self,
        method: &str,
        params: Value,
        timeout: Duration,
    ) -> Result<Value, RcError> {
        let resp = self
            .http
            .post(format!("{}{}", self.base_url, method))
            .basic_auth(&self.user, Some(&self.pass))
            .timeout(timeout)
            .json(&params)
            .send()
            .await?;
        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(RcError::Status {
                method: method.to_string(),
                status: status.as_u16(),
                body: body.chars().take(500).collect(),
            });
        }
        Ok(resp.json::<Value>().await?)
    }

    /// `core/version`: returns the engine version string.
    pub async fn version(&self, timeout: Duration) -> Result<String, RcError> {
        let v = self.call("core/version", json!({}), timeout).await?;
        Ok(v.get("version")
            .and_then(Value::as_str)
            .unwrap_or("unknown")
            .to_string())
    }

    /// `rc/noop`: cheap liveness probe.
    pub async fn noop(&self, timeout: Duration) -> Result<(), RcError> {
        self.call("rc/noop", json!({}), timeout).await.map(|_| ())
    }

    /// `core/quit`: asks the engine to exit cleanly.
    pub async fn quit(&self, timeout: Duration) -> Result<(), RcError> {
        self.call("core/quit", json!({ "exitCode": 0 }), timeout)
            .await
            .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_output_hides_password() {
        let c = RcClient::new(5572, "gx".into(), "s3cr3t-value".into());
        let dbg = format!("{c:?}");
        assert!(dbg.contains("127.0.0.1:5572"));
        assert!(!dbg.contains("s3cr3t-value"));
        assert_eq!(c.base_url(), "http://127.0.0.1:5572/");
    }

    #[tokio::test]
    async fn unreachable_engine_is_an_error() {
        // Port 1 on loopback is essentially never listening.
        let c = RcClient::new(1, "u".into(), "p".into());
        assert!(c.noop(Duration::from_millis(500)).await.is_err());
    }
}
