//! Backlog REST API v2 の client（読取りと書込み）。

use std::path::Path;
use std::time::Duration;

use serde_json::Value;
use ureq::unversioned::multipart::{Form, Part};
use ureq::{Agent, RequestBuilder};

use crate::{Error, ErrorKind, Write};

/// 1回の要求の時間切れ。
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

/// 添付のファイルの送信とダウンロードの全体の時間切れ。50 MiB の送信に約 46 秒かかるので、他の要求より長くする。
const FILE_TIMEOUT: Duration = Duration::from_secs(600);
/// 添付のファイルの送信とダウンロードで、接続を待つ時間。
const FILE_CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
/// 添付のファイルの送信とダウンロードで、読み書きが止まったと判断する時間。
const FILE_STALL_TIMEOUT: Duration = Duration::from_secs(60);

/// 添付のファイルの送信とダウンロードの時間切れにする。
fn with_file_timeouts<B>(request: RequestBuilder<B>) -> RequestBuilder<B> {
    request
        .config()
        .timeout_global(Some(FILE_TIMEOUT))
        .timeout_connect(Some(FILE_CONNECT_TIMEOUT))
        .timeout_per_read(Some(FILE_STALL_TIMEOUT))
        .timeout_per_write(Some(FILE_STALL_TIMEOUT))
        .build()
}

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

    /// `path` の応答の本体を、メモリに溜めずに `out` へ流して書く（大きさの上限なし）。成功は 2xx。
    pub fn download(&self, path: &str, out: &mut impl std::io::Write) -> Result<(), Error> {
        let request = self.agent.get(format!("{}{path}", self.base_url));
        let mut response = with_file_timeouts(request)
            .header("Backlog-API-Key", &self.api_key)
            .call()
            .map_err(|e| Error::network(format!("Backlog と通信できませんでした: {e}")))?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(api_error(status, response.body_mut().read_to_string().ok()));
        }
        std::io::copy(&mut response.body_mut().as_reader(), out)
            .map(|_| ())
            .map_err(|e| Error::network(format!("添付を読み書きできませんでした: {e}")))
    }

    /// 課題の作成。`POST` で form を送り、成功は 201。失敗には書込みの結果（`write`）が付く。
    pub fn post_form(&self, path: &str, form: &[(&str, String)]) -> Result<Value, Error> {
        self.post_form_expecting(path, form, 201)
    }

    /// `POST` で form を送り、成功は `expected` の status（関連課題の追加は 200）。失敗には書込みの結果（`write`）が付く。
    pub fn post_form_expecting(
        &self,
        path: &str,
        form: &[(&str, String)],
        expected: u16,
    ) -> Result<Value, Error> {
        let request = self.agent.post(format!("{}{path}", self.base_url));
        self.send_form(request, form, expected)
    }

    /// `DELETE` を送り、成功は 200。失敗には書込みの結果（`write`）が付く（`send_form` と同じ判定）。
    pub fn delete(&self, path: &str) -> Result<Value, Error> {
        let response = self
            .agent
            .delete(format!("{}{path}", self.base_url))
            .header("Backlog-API-Key", &self.api_key)
            .call();
        written_json(response, 200)
    }

    /// 添付のファイルを `name` の名前で送り、`attachmentId[]` に渡す ID を返す。成功は 200。
    /// 失敗しても課題とコメントは変わらないので、書込みの結果は常に未実施。
    pub fn upload_attachment(&self, path: &Path, name: &str) -> Result<u64, Error> {
        self.send_file(path, name).map_err(|mut err| {
            err.write = Some(Write::NotPerformed);
            err
        })
    }

    fn send_file(&self, path: &Path, name: &str) -> Result<u64, Error> {
        // ureq は filename をエスケープしない。
        let part = Part::file(path)
            .map_err(|e| {
                Error::input(format!(
                    "添付するファイル {} を読めません: {e}",
                    path.display()
                ))
            })?
            .file_name(&name.replace('"', "\\\""));
        let request = self
            .agent
            .post(format!("{}/space/attachment", self.base_url));
        let response = with_file_timeouts(request)
            .header("Backlog-API-Key", &self.api_key)
            .send(Form::new().part("file", part))
            .map_err(|e| Error::network(format!("{name} を送れませんでした: {e}")))?;
        read_json(response, |status| status == 200)?
            .get("id")
            .and_then(Value::as_u64)
            .ok_or_else(|| Error::network("Backlog の添付の送信の応答に id がありません"))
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
            .send_form(form.iter().map(|(k, v)| (*k, v.as_str())));
        written_json(response, expected)
    }
}

/// 書込みの応答。`expected` の status なら本文の JSON を返す。失敗には書込みの結果を付ける: `expected` なら実施済み
/// （本文を読めなかった）、4xx は未実施、それ以外は結果不明。応答が得られなければ `write_of_send_error`。
fn written_json(
    response: Result<ureq::http::Response<ureq::Body>, ureq::Error>,
    expected: u16,
) -> Result<Value, Error> {
    let response = response.map_err(|e| {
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
        return Err(api_error(status, body.ok()));
    }
    let text =
        body.map_err(|e| Error::network(format!("Backlog の応答を読めませんでした: {e}")))?;
    serde_json::from_str(&text)
        .map_err(|e| Error::network(format!("Backlog の応答が JSON ではありません: {e}")))
}

/// 成功でない status の API エラー。`body` に Backlog の `errors` があれば最初の message を添える。
fn api_error(status: u16, body: Option<String>) -> Error {
    let errors = body
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|v| v.get("errors").cloned());
    let detail = errors
        .as_ref()
        .and_then(|e| e.get(0))
        .and_then(|e| e.get("message"))
        .and_then(Value::as_str)
        .map(|m| format!(": {m}"))
        .unwrap_or_default();
    Error {
        kind: ErrorKind::Api,
        message: format!("Backlog がエラーを返しました（HTTP {status}）{detail}"),
        status: Some(status),
        errors,
        write: None,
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

    /// 要求を Content-Length まで読む。返り値はヘッダーと本体。
    fn read_request(stream: &mut TcpStream) -> (String, Vec<u8>) {
        let mut reader = BufReader::new(stream);
        let mut head = String::new();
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
            head.push_str(&line);
        }
        let mut body = vec![0; length];
        reader.read_exact(&mut body).unwrap();
        (head, body)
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
    fn post_expecting_200_is_performed_and_201_is_unknown() {
        // 関連課題の追加の成功は 200。
        let (url, count) = serve(|s| respond(s, "200 OK", r#"{"id":3}"#));
        let body = Client::new(url, "key", TIMEOUT)
            .post_form_expecting("/issues/A-1/relatedIssues", &form(), 200)
            .unwrap();
        assert_eq!(body["id"], 3);
        assert_eq!(count.load(Ordering::SeqCst), 1);
        let (url, count) = serve(|s| respond(s, "201 Created", r#"{"id":3}"#));
        let err = Client::new(url, "key", TIMEOUT)
            .post_form_expecting("/issues/A-1/relatedIssues", &form(), 200)
            .unwrap_err();
        assert_eq!(err.write, Some(Write::Unknown));
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn delete_200_returns_body() {
        let (url, count) = serve(|s| respond(s, "200 OK", r#"{"id":4}"#));
        let body = Client::new(url, "key", TIMEOUT)
            .delete("/issues/A-1/relatedIssues/4")
            .unwrap();
        assert_eq!(body["id"], 4);
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn delete_404_is_not_performed_with_backlog_errors() {
        let (url, count) = serve(|s| {
            respond(
                s,
                "404 Not Found",
                r#"{"errors":[{"message":"Issue relation not found","code":6,"moreInfo":""}]}"#,
            )
        });
        let err = Client::new(url, "key", TIMEOUT)
            .delete("/issues/A-1/relatedIssues/4")
            .unwrap_err();
        assert!(matches!(err.kind, ErrorKind::Api));
        assert_eq!(err.status, Some(404));
        assert_eq!(
            err.message,
            "Backlog がエラーを返しました（HTTP 404）: Issue relation not found"
        );
        assert_eq!(err.write, Some(Write::NotPerformed));
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn upload_attachment_sends_the_file_with_an_escaped_name() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let request = read_request(&mut stream);
            respond(&mut stream, "200 OK", r#"{"id":5}"#);
            request
        });
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(b"\x00png\r\nbytes").unwrap();
        let id = Client::new(url, "key", TIMEOUT)
            .upload_attachment(file.path(), "図 \"1\".png")
            .unwrap();
        assert_eq!(id, 5);
        let (head, body) = server.join().unwrap();
        assert!(head.starts_with("POST /space/attachment HTTP/1.1\r\n"));
        assert!(
            head.to_ascii_lowercase()
                .contains("\r\nbacklog-api-key: key\r\n")
        );
        let boundary = head
            .split_once("boundary=")
            .and_then(|(_, rest)| rest.split_once("\r\n"))
            .unwrap()
            .0;
        assert_eq!(
            String::from_utf8(body).unwrap(),
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"図 \\\"1\\\".png\"\r\n\r\n\0png\r\nbytes\r\n--{boundary}--\r\n"
            )
        );
    }

    #[test]
    fn upload_attachment_failures_are_always_not_performed() {
        let file = tempfile::NamedTempFile::new().unwrap();
        let replies: [fn(&mut TcpStream); 4] = [
            |s| respond(s, "400 Bad Request", "{}"),
            |s| respond(s, "500 Internal Server Error", "{}"),
            |s| s.shutdown(std::net::Shutdown::Both).unwrap(),
            |s| respond(s, "200 OK", "not json"),
        ];
        for reply in replies {
            let (url, count) = serve(reply);
            let err = Client::new(url, "key", TIMEOUT)
                .upload_attachment(file.path(), "a.txt")
                .unwrap_err();
            assert_eq!(err.write, Some(Write::NotPerformed), "{}", err.message);
            assert_eq!(count.load(Ordering::SeqCst), 1);
        }
    }

    #[test]
    fn download_writes_the_body_as_is() {
        let (url, count) = serve(|s| respond(s, "200 OK", "\u{0}png\r\nbytes"));
        let mut out = Vec::new();
        Client::new(url, "key", TIMEOUT)
            .download("/issues/A-1/attachments/1", &mut out)
            .unwrap();
        assert_eq!(out, b"\x00png\r\nbytes");
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn download_truncated_body_is_network_error() {
        let (url, count) = serve(|s| {
            s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\npng")
                .unwrap()
        });
        let err = Client::new(url, "key", TIMEOUT)
            .download("/issues/A-1/attachments/1", &mut Vec::new())
            .unwrap_err();
        assert!(matches!(err.kind, ErrorKind::Network));
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn download_error_status_is_api_error_with_message() {
        let (url, count) = serve(|s| {
            respond(
                s,
                "404 Not Found",
                r#"{"errors":[{"message":"No attachment.","code":6,"moreInfo":""}]}"#,
            )
        });
        let mut out = Vec::new();
        let err = Client::new(url, "key", TIMEOUT)
            .download("/issues/A-1/attachments/1", &mut out)
            .unwrap_err();
        assert!(matches!(err.kind, ErrorKind::Api));
        assert_eq!(err.status, Some(404));
        assert_eq!(
            err.message,
            "Backlog がエラーを返しました（HTTP 404）: No attachment."
        );
        assert!(out.is_empty());
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn download_does_not_follow_redirect() {
        let (url, count) = serve(|s| {
            s.write_all(b"HTTP/1.1 302 Found\r\nLocation: /elsewhere\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                .unwrap()
        });
        let mut out = Vec::new();
        let err = Client::new(url, "key", TIMEOUT)
            .download("/issues/A-1/attachments/1", &mut out)
            .unwrap_err();
        assert!(matches!(err.kind, ErrorKind::Api));
        assert_eq!(err.status, Some(302));
        assert!(out.is_empty());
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
