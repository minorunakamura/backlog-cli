//! Backlog REST API v2 の client（読取り）。

use std::time::Duration;

use serde_json::Value;
use ureq::Agent;

use crate::{Error, ErrorKind};

/// 1回の要求の時間切れ。
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

pub struct Client {
    agent: Agent,
    base_url: String,
    api_key: String,
}

impl Client {
    /// `base_url` は `https://<space>/api/v2` の形。redirect に従わず、自動で再送しない。
    pub fn new(base_url: impl Into<String>, api_key: impl Into<String>, timeout: Duration) -> Self {
        let agent = Agent::config_builder()
            .max_redirects(0)
            .http_status_as_error(false)
            .timeout_global(Some(timeout))
            .build()
            .new_agent();
        Client {
            agent,
            base_url: base_url.into(),
            api_key: api_key.into(),
        }
    }

    /// `path` は `/projects` の形。応答の JSON をそのまま返す。
    pub fn get(&self, path: &str) -> Result<Value, Error> {
        let mut response = self
            .agent
            .get(format!("{}{path}", self.base_url))
            .header("Backlog-API-Key", &self.api_key)
            .call()
            .map_err(|e| Error::network(format!("Backlog と通信できませんでした: {e}")))?;
        let status = response.status().as_u16();
        let body = response.body_mut().read_to_string();
        if !(200..300).contains(&status) {
            let errors = body
                .ok()
                .and_then(|text| serde_json::from_str::<Value>(&text).ok())
                .and_then(|v| v.get("errors").cloned());
            let detail = errors
                .as_ref()
                .and_then(|e| e.get(0))
                .and_then(|e| e.get("message"))
                .and_then(Value::as_str)
                .map(|m| format!(": {m}"))
                .unwrap_or_default();
            return Err(Error {
                kind: ErrorKind::Api,
                message: format!("Backlog がエラーを返しました（HTTP {status}）{detail}"),
                status: Some(status),
                errors,
            });
        }
        let text =
            body.map_err(|e| Error::network(format!("Backlog の応答を読めませんでした: {e}")))?;
        serde_json::from_str(&text)
            .map_err(|e| Error::network(format!("Backlog の応答が JSON ではありません: {e}")))
    }
}

/// パスの1区間に入れる値を percent-encode する。
pub fn path_segment(value: &str) -> String {
    let mut out = String::new();
    for b in value.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}
