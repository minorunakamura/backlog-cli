//! Backlog REST API v2 の client（読取りと書込み）。

use std::time::Duration;

use serde_json::Value;
use ureq::Agent;

use crate::{Error, ErrorKind, Write};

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
        let response = self
            .agent
            .get(format!("{}{path}", self.base_url))
            .header("Backlog-API-Key", &self.api_key)
            .call()
            .map_err(|e| Error::network(format!("Backlog と通信できませんでした: {e}")))?;
        read_json(response, |status| (200..300).contains(&status))
    }

    /// 課題の作成。`POST` で form を送り、成功は 201。失敗には書込みの結果（`write`）が付く。
    pub fn post_form(&self, path: &str, form: &[(&str, String)]) -> Result<Value, Error> {
        let request = self.agent.post(format!("{}{path}", self.base_url));
        self.send_form(request, form, 201)
    }

    /// 課題の更新。`PATCH` で form を送り、成功は 200。失敗には書込みの結果（`write`）が付く。
    pub fn patch_form(&self, path: &str, form: &[(&str, String)]) -> Result<Value, Error> {
        let request = self.agent.patch(format!("{}{path}", self.base_url));
        self.send_form(request, form, 200)
    }

    fn send_form(
        &self,
        request: ureq::RequestBuilder<ureq::typestate::WithBody>,
        form: &[(&str, String)],
        expected: u16,
    ) -> Result<Value, Error> {
        let response = request
            .header("Backlog-API-Key", &self.api_key)
            .send_form(form.iter().map(|(k, v)| (*k, v.as_str())))
            .map_err(|e| {
                let mut err = Error::network(format!("Backlog と通信できませんでした: {e}"));
                err.write = Some(write_of_send_error(&e));
                err
            })?;
        let status = response.status().as_u16();
        read_json(response, |s| s == expected).map_err(|mut err| {
            err.write = Some(if status == expected {
                Write::Performed
            } else if (400..500).contains(&status) {
                Write::NotPerformed
            } else {
                Write::Unknown
            });
            err
        })
    }
}

/// 応答が得られなかった送信の失敗の、書込みの結果。送信前と確実に分かるものだけ未実施にする。
/// 接続拒否: ureq が `Io(ConnectionRefused)` を作るのは接続の段階だけ。確立した TCP 接続の切断は、OS が `ConnectionReset` や `BrokenPipe` として返す（OS の挙動）。
/// 時間切れは `timeout_global` だけを設定しているため `Timeout::Global` になりうり、接続の前か後かを判別できないので結果不明。
fn write_of_send_error(err: &ureq::Error) -> Write {
    match err {
        ureq::Error::HostNotFound
        | ureq::Error::ConnectionFailed
        | ureq::Error::Timeout(ureq::Timeout::Resolve | ureq::Timeout::Connect) => {
            Write::NotPerformed
        }
        ureq::Error::Io(e) if e.kind() == std::io::ErrorKind::ConnectionRefused => {
            Write::NotPerformed
        }
        _ => Write::Unknown,
    }
}

/// `success` に当たる status なら本文を JSON で返す。それ以外は Backlog の `errors` を添えた API エラー。
fn read_json(
    mut response: ureq::http::Response<ureq::Body>,
    success: impl Fn(u16) -> bool,
) -> Result<Value, Error> {
    let status = response.status().as_u16();
    let body = response.body_mut().read_to_string();
    if !success(status) {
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
            write: None,
        });
    }
    let text =
        body.map_err(|e| Error::network(format!("Backlog の応答を読めませんでした: {e}")))?;
    serde_json::from_str(&text)
        .map_err(|e| Error::network(format!("Backlog の応答が JSON ではありません: {e}")))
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

#[cfg(test)]
mod tests {
    use super::Client;
    use crate::{ErrorKind, Write};
    use std::io::{BufRead, BufReader, Read, Write as _};
    use std::net::{TcpListener, TcpStream};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    const TIMEOUT: Duration = Duration::from_millis(300);

    /// localhost の server を立てる。要求を Content-Length まで読んでから数え、`reply` で応答する。
    /// 返り値は基底 URL と、受けた要求の数。
    fn serve(reply: fn(&mut TcpStream)) -> (String, Arc<AtomicUsize>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let count = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&count);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let counted = Arc::clone(&counted);
                std::thread::spawn(move || {
                    read_request(&mut stream);
                    counted.fetch_add(1, Ordering::SeqCst);
                    reply(&mut stream);
                });
            }
        });
        (url, count)
    }

    fn read_request(stream: &mut TcpStream) {
        let mut reader = BufReader::new(stream);
        let mut length = 0;
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            if line == "\r\n" || line.is_empty() {
                break;
            }
            if let Some((name, value)) = line.split_once(':')
                && name.eq_ignore_ascii_case("content-length")
            {
                length = value.trim().parse().unwrap();
            }
        }
        let mut body = vec![0; length];
        reader.read_exact(&mut body).unwrap();
    }

    fn respond(stream: &mut TcpStream, head: &str, body: &str) {
        let text = format!(
            "HTTP/1.1 {head}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(text.as_bytes()).unwrap();
    }

    fn form() -> Vec<(&'static str, String)> {
        vec![
            ("summary", "件名".to_string()),
            ("milestoneId[]", String::new()),
        ]
    }

    #[test]
    fn created_201_is_performed_and_returns_body() {
        let (url, count) = serve(|s| respond(s, "201 Created", r#"{"id":1}"#));
        let client = Client::new(url, "key", TIMEOUT);
        let body = client.post_form("/issues", &form()).unwrap();
        assert_eq!(body["id"], 1);
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn rejected_400_is_not_performed_with_backlog_errors() {
        let (url, count) = serve(|s| {
            respond(
                s,
                "400 Bad Request",
                r#"{"errors":[{"message":"bad","code":7,"moreInfo":""}]}"#,
            )
        });
        let err = Client::new(url, "key", TIMEOUT)
            .post_form("/issues", &form())
            .unwrap_err();
        assert!(matches!(err.kind, ErrorKind::Api));
        assert_eq!(err.status, Some(400));
        assert_eq!(err.errors.unwrap()[0]["code"], 7);
        assert_eq!(err.write, Some(Write::NotPerformed));
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn server_error_500_is_unknown() {
        let (url, count) = serve(|s| respond(s, "500 Internal Server Error", "{}"));
        let err = Client::new(url, "key", TIMEOUT)
            .post_form("/issues", &form())
            .unwrap_err();
        assert!(matches!(err.kind, ErrorKind::Api));
        assert_eq!(err.status, Some(500));
        assert_eq!(err.write, Some(Write::Unknown));
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn redirect_302_is_unknown_and_not_followed() {
        let (url, count) = serve(|s| {
            s.write_all(b"HTTP/1.1 302 Found\r\nLocation: /elsewhere\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                .unwrap()
        });
        let err = Client::new(url, "key", TIMEOUT)
            .post_form("/issues", &form())
            .unwrap_err();
        assert_eq!(err.write, Some(Write::Unknown));
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn unexpected_success_status_is_unknown() {
        // 作成の成功は 201 だけ。200 は期待した応答ではない。
        let (url, count) = serve(|s| respond(s, "200 OK", r#"{"id":1}"#));
        let err = Client::new(url, "key", TIMEOUT)
            .post_form("/issues", &form())
            .unwrap_err();
        assert_eq!(err.write, Some(Write::Unknown));
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn disconnect_after_reading_request_is_unknown() {
        let (url, count) = serve(|s| s.shutdown(std::net::Shutdown::Both).unwrap());
        let err = Client::new(url, "key", TIMEOUT)
            .post_form("/issues", &form())
            .unwrap_err();
        assert!(matches!(err.kind, ErrorKind::Network));
        assert_eq!(err.write, Some(Write::Unknown));
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn no_response_times_out_as_unknown() {
        let (url, count) = serve(|_| std::thread::sleep(Duration::from_secs(3)));
        let err = Client::new(url, "key", TIMEOUT)
            .patch_form("/issues/1", &form())
            .unwrap_err();
        assert!(matches!(err.kind, ErrorKind::Network));
        assert_eq!(err.write, Some(Write::Unknown));
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn truncated_body_after_201_is_performed() {
        let (url, count) = serve(|s| {
            s.write_all(b"HTTP/1.1 201 Created\r\nContent-Length: 100\r\n\r\n{\"id\":")
                .unwrap()
        });
        let err = Client::new(url, "key", TIMEOUT)
            .post_form("/issues", &form())
            .unwrap_err();
        assert!(matches!(err.kind, ErrorKind::Network));
        assert_eq!(err.write, Some(Write::Performed));
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn non_json_body_after_200_update_is_performed() {
        let (url, count) = serve(|s| respond(s, "200 OK", "not json"));
        let err = Client::new(url, "key", TIMEOUT)
            .patch_form("/issues/1", &form())
            .unwrap_err();
        assert!(matches!(err.kind, ErrorKind::Network));
        assert_eq!(err.write, Some(Write::Performed));
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn updated_200_returns_body() {
        let (url, count) = serve(|s| respond(s, "200 OK", r#"{"id":2}"#));
        let body = Client::new(url, "key", TIMEOUT)
            .patch_form("/issues/1", &form())
            .unwrap();
        assert_eq!(body["id"], 2);
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn connection_refused_is_not_performed() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        drop(listener);
        let err = Client::new(url, "key", TIMEOUT)
            .post_form("/issues", &form())
            .unwrap_err();
        assert!(matches!(err.kind, ErrorKind::Network));
        assert_eq!(err.write, Some(Write::NotPerformed), "{}", err.message);
    }
}
