use std::io::{ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use super::*;

type MockResponse = (String, String, String);

struct TestServer {
    addr: SocketAddr,
    requests: Arc<Mutex<Vec<String>>>,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl TestServer {
    fn start(responses: Vec<MockResponse>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let addr = listener.local_addr().unwrap();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let req_log = Arc::clone(&requests);
        let stop_flag = Arc::clone(&stop);
        let handle = thread::spawn(move || {
            let mut index = 0usize;
            while !stop_flag.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        stream
                            .set_read_timeout(Some(Duration::from_secs(2)))
                            .ok();
                        let mut buf = Vec::new();
                        let mut chunk = [0u8; 1024];
                        loop {
                            match stream.read(&mut chunk) {
                                Ok(0) => break,
                                Ok(n) => {
                                    buf.extend_from_slice(&chunk[..n]);
                                    if buf.windows(4).any(|window| window == b"\r\n\r\n") {
                                        break;
                                    }
                                }
                                Err(_) => break,
                            }
                        }
                        req_log
                            .lock()
                            .unwrap()
                            .push(String::from_utf8_lossy(&buf).into_owned());
                        let (status, headers, body) = if index < responses.len() {
                            responses[index].clone()
                        } else {
                            responses.last().cloned().unwrap_or_default()
                        };
                        index += 1;
                        let response = format!(
                            "HTTP/1.1 {status}\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                            body.len()
                        );
                        let _ = stream.write_all(response.as_bytes());
                        let _ = stream.flush();
                    }
                    Err(err) if err.kind() == ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(2));
                    }
                    Err(_) => break,
                }
            }
        });
        Self {
            addr,
            requests,
            stop,
            handle: Some(handle),
        }
    }

    fn url(&self, path: &str) -> String {
        format!("http://{}{path}", self.addr)
    }

    fn hits(&self) -> usize {
        self.requests.lock().unwrap().len()
    }

    fn request(&self, index: usize) -> String {
        self.requests.lock().unwrap()[index].clone()
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn ok_response(headers: &str, body: &str) -> MockResponse {
    ("200 OK".into(), headers.into(), body.into())
}

fn temp_dir(prefix: &str) -> std::path::PathBuf {
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("{prefix}-{}-{unique}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn memory_cache_is_shared_across_clients() {
    let server = TestServer::start(vec![ok_response(
        "Content-Type: text/plain\r\nCache-Control: max-age=60\r\n",
        "shared",
    )]);
    let url = server.url("/memory-cache");
    let first = HttpClient::new().get_text(&url).unwrap();
    let second = HttpClient::new().get_text(&url).unwrap();
    assert_eq!(first, "shared");
    assert_eq!(second, "shared");
    assert_eq!(server.hits(), 1);
}

#[test]
fn stale_cache_revalidates_with_etag_and_304() {
    let server = TestServer::start(vec![
        ok_response(
            "Content-Type: text/plain\r\nCache-Control: no-cache\r\nETag: \"v1\"\r\n",
            "payload",
        ),
        (
            "304 Not Modified".into(),
            "ETag: \"v2\"\r\nCache-Control: max-age=60\r\n".into(),
            String::new(),
        ),
    ]);
    let url = server.url("/revalidate");
    let client = HttpClient::new();
    assert_eq!(client.get_text(&url).unwrap(), "payload");
    assert_eq!(client.get_text(&url).unwrap(), "payload");
    assert_eq!(server.hits(), 2);
    assert!(
        server
            .request(1)
            .to_lowercase()
            .contains("if-none-match: \"v1\"")
    );
    assert_eq!(client.get_text(&url).unwrap(), "payload");
    assert_eq!(server.hits(), 2);
}

#[test]
fn disk_cache_persists_across_clients_and_no_store_is_skipped() {
    let dir = temp_dir("less-http-cache");
    let server = TestServer::start(vec![ok_response(
        "Cache-Control: max-age=3600\r\n",
        "disk-body",
    )]);
    let url = server.url("/disk");
    let first = HttpClient::with_cache_dir(&dir).get_text(&url).unwrap();
    let second = HttpClient::with_cache_dir(&dir).get_text(&url).unwrap();
    assert_eq!(first, "disk-body");
    assert_eq!(second, "disk-body");
    assert_eq!(server.hits(), 1);
    let _ = std::fs::remove_dir_all(&dir);

    let no_store_server = TestServer::start(vec![
        ok_response("Cache-Control: no-store\r\n", "one"),
        ok_response("Cache-Control: no-store\r\n", "two"),
    ]);
    let no_store_url = no_store_server.url("/no-store");
    let client = HttpClient::new();
    assert_eq!(client.get_text(&no_store_url).unwrap(), "one");
    assert_eq!(client.get_text(&no_store_url).unwrap(), "two");
    assert_eq!(no_store_server.hits(), 2);
}

#[test]
fn conditional_get_returns_headers_and_handles_not_modified() {
    let server = TestServer::start(vec![
        ok_response(
            "Content-Type: image/png\r\nCache-Control: max-age=60\r\nETag: \"abc\"\r\n",
            "img",
        ),
        (
            "304 Not Modified".into(),
            "ETag: \"def\"\r\n".into(),
            String::new(),
        ),
    ]);
    let url = server.url("/image");
    let client = HttpClient::new();
    let first = client.get_conditional(&url, None, None, 1024).unwrap();
    assert_eq!(first.status, 200);
    assert_eq!(first.body, b"img");
    assert_eq!(first.etag.as_deref(), Some("\"abc\""));
    assert_eq!(first.content_type.as_deref(), Some("image/png"));
    assert_eq!(first.cache_control.as_deref(), Some("max-age=60"));
    let second = client
        .get_conditional(&url, first.etag.as_deref(), None, 1024)
        .unwrap();
    assert_eq!(second.status, 304);
    assert!(second.body.is_empty());
    assert_eq!(second.etag.as_deref(), Some("\"def\""));
    assert!(
        server
            .request(1)
            .to_lowercase()
            .contains("if-none-match: \"abc\"")
    );
}
