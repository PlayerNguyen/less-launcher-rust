use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use less_core::LogLevel;
use less_http_client::HttpClient;

use crate::{
    AuthObserver, LaunchAuth, MicrosoftAuthConfig, MicrosoftAuthenticator, resolve_auth,
};

#[derive(Clone, Debug)]
struct Request {
    path: String,
    headers: String,
    body: String,
}

#[derive(Clone, Debug)]
struct Response {
    status: u16,
    body: String,
}

impl Response {
    fn ok_json(value: serde_json::Value) -> Self {
        Response {
            status: 200,
            body: value.to_string(),
        }
    }

    fn status(status: u16, value: serde_json::Value) -> Self {
        Response {
            status,
            body: value.to_string(),
        }
    }
}

struct MockServer {
    base_url: String,
    requests: Arc<Mutex<Vec<Request>>>,
    stop: Arc<AtomicBool>,
    handle: Option<thread::JoinHandle<()>>,
}

impl MockServer {
    fn start<F>(handler: F) -> Self
    where
        F: Fn(&Request, &str) -> Response + Send + Sync + 'static,
    {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let base_url = format!("http://{addr}");
        let requests = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        listener.set_nonblocking(true).unwrap();
        let worker_requests = requests.clone();
        let worker_stop = stop.clone();
        let handler = Arc::new(handler);
        let worker_base = base_url.clone();
        let handle = thread::spawn(move || {
            while !worker_stop.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        serve(stream, &handler, &worker_base, &worker_requests)
                    }
                    Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });
        MockServer {
            base_url,
            requests,
            stop,
            handle: Some(handle),
        }
    }

    fn config(&self, client_id: &str) -> MicrosoftAuthConfig {
        MicrosoftAuthConfig {
            client_id: client_id.to_string(),
            device_code_url: format!("{}/device", self.base_url),
            token_url: format!("{}/token", self.base_url),
            xbox_live_url: format!("{}/xbox", self.base_url),
            xsts_url: format!("{}/xsts", self.base_url),
            minecraft_login_url: format!("{}/minecraft", self.base_url),
            minecraft_profile_url: format!("{}/profile", self.base_url),
        }
    }

    fn count(&self, path: &str) -> usize {
        self.requests
            .lock()
            .unwrap()
            .iter()
            .filter(|request| request.path == path)
            .count()
    }

}

impl Drop for MockServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn read_request(stream: &mut TcpStream) -> Request {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut raw = Vec::new();
    let mut buffer = [0u8; 4096];
    loop {
        match stream.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(read) => {
                raw.extend_from_slice(&buffer[..read]);
                if let Some(position) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
                    let header_end = position + 4;
                    let headers = String::from_utf8_lossy(&raw[..header_end]).to_string();
                    let lower = headers.to_ascii_lowercase();
                    let length = lower
                        .lines()
                        .find_map(|line| {
                            let (name, value) = line.split_once(':')?;
                            name.trim()
                                .eq("content-length")
                                .then(|| value.trim().parse::<usize>().ok())
                                .flatten()
                        })
                        .unwrap_or(0);
                    while raw.len() < header_end + length {
                        match stream.read(&mut buffer) {
                            Ok(0) | Err(_) => break,
                            Ok(read) => raw.extend_from_slice(&buffer[..read]),
                        }
                    }
                    let text = String::from_utf8_lossy(&raw);
                    let (head, body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
                    let path = head
                        .lines()
                        .next()
                        .and_then(|line| line.split_whitespace().nth(1))
                        .unwrap_or("/")
                        .to_string();
                    return Request {
                        path,
                        headers: head.to_string(),
                        body: body.to_string(),
                    };
                }
            }
        }
    }
    Request {
        path: "/".into(),
        headers: String::new(),
        body: String::new(),
    }
}

fn serve<F>(
    mut stream: TcpStream,
    handler: &Arc<F>,
    base_url: &str,
    requests: &Arc<Mutex<Vec<Request>>>,
) where
    F: Fn(&Request, &str) -> Response,
{
    let request = read_request(&mut stream);
    let response = handler(&request, base_url);
    requests.lock().unwrap().push(request);
    let reason = if response.status == 200 {
        "OK"
    } else {
        "Error"
    };
    let head = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        response.status,
        reason,
        response.body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(response.body.as_bytes());
    let _ = stream.flush();
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

fn chain_routes(request: &Request, base: &str, profile_token: &str) -> Option<Response> {
    match request.path.as_str() {
        "/xbox" => Some(Response::ok_json(serde_json::json!({
            "Token": "xbl-token",
            "DisplayClaims": { "xui": [{ "uhs": "uhs-123", "xid": "xuid-42" }] }
        }))),
        "/xsts" => Some(Response::ok_json(serde_json::json!({
            "Token": "xsts-token",
            "DisplayClaims": { "xui": [{ "uhs": "uhs-123", "xid": "xuid-42" }] }
        }))),
        "/minecraft" => Some(Response::ok_json(serde_json::json!({
            "access_token": profile_token,
            "expires_in": 86400
        }))),
        "/profile" => Some(Response::ok_json(serde_json::json!({
            "id": "uuid-new",
            "name": "NewName"
        }))),
        _ => {
            let _ = base;
            None
        }
    }
}

#[derive(Default)]
struct Observer {
    lines: Mutex<Vec<String>>,
    refreshes: AtomicUsize,
}

impl AuthObserver for Observer {
    fn log(&self, _level: LogLevel, message: &str) {
        if message.contains("Refreshed") {
            self.refreshes.fetch_add(1, Ordering::SeqCst);
        }
        self.lines.lock().unwrap().push(message.to_string());
    }
}

#[test]
fn fresh_stored_token_is_validated_without_refreshing() {
    let server = MockServer::start(|request, _| match request.path.as_str() {
        "/profile" => {
            if request.headers.contains("Bearer fresh-token") {
                Response::ok_json(serde_json::json!({ "id": "uuid-fresh", "name": "Fresh" }))
            } else {
                Response::status(401, serde_json::json!({ "error": "unauthorized" }))
            }
        }
        _ => Response::status(404, serde_json::json!({})),
    });
    let observer = Observer::default();
    let info = resolve_auth(
        &HttpClient::new(),
        &LaunchAuth::Microsoft {
            username: "Old".into(),
            uuid: "uuid-old".into(),
            access_token: "fresh-token".into(),
            refresh_token: "refresh-1".into(),
            xuid: "xuid-old".into(),
            client_id: "client".into(),
            expires_at: now() + 3600,
        },
        &server.config("client"),
        &AtomicBool::new(false),
        &observer,
    )
    .unwrap();
    assert_eq!(info.access_token, "fresh-token");
    assert_eq!(info.username, "Fresh");
    assert_eq!(info.uuid, "uuid-fresh");
    assert_eq!(info.xuid, "xuid-old");
    assert_eq!(server.count("/token"), 0);
    assert_eq!(observer.refreshes.load(Ordering::SeqCst), 0);
}

#[test]
fn expired_stored_token_uses_refresh_grant_and_updates_profile() {
    let server = MockServer::start(|request, _| {
        if request.path == "/token" {
            assert!(request.body.contains("grant_type=refresh_token"));
            assert!(request.body.contains("refresh_token=refresh-1"));
            return Response::ok_json(serde_json::json!({
                "access_token": "ms-access-2",
                "refresh_token": "refresh-2",
                "expires_in": 3600,
                "token_type": "Bearer"
            }));
        }
        if let Some(response) = chain_routes(request, "", "mc-new") {
            return response;
        }
        Response::status(404, serde_json::json!({}))
    });
    let observer = Observer::default();
    let info = resolve_auth(
        &HttpClient::new(),
        &LaunchAuth::Microsoft {
            username: "Old".into(),
            uuid: "uuid-old".into(),
            access_token: "old-mc-token".into(),
            refresh_token: "refresh-1".into(),
            xuid: String::new(),
            client_id: String::new(),
            expires_at: 1,
        },
        &server.config("client"),
        &AtomicBool::new(false),
        &observer,
    )
    .unwrap();
    assert_eq!(info.access_token, "mc-new");
    assert_eq!(info.username, "NewName");
    assert_eq!(info.uuid, "uuid-new");
    assert_eq!(info.xuid, "xuid-42");
    assert_eq!(info.client_id, "client");
    assert_eq!(server.count("/token"), 1);
    assert_eq!(server.count("/profile"), 1, "refresh fetches profile through chain");
    assert_eq!(observer.refreshes.load(Ordering::SeqCst), 1);
    assert!(
        !observer.lines.lock().unwrap().iter().any(|line| line.contains("refresh-2")),
        "refresh tokens must never be logged"
    );
}

#[test]
fn stored_token_rejected_with_401_triggers_refresh() {
    let server = MockServer::start(|request, _| {
        if request.path == "/profile" {
            if request.headers.contains("Bearer stale-token") {
                return Response::status(401, serde_json::json!({ "error": "unauthorized" }));
            }
            return Response::ok_json(serde_json::json!({
                "id": "uuid-new",
                "name": "NewName"
            }));
        }
        if request.path == "/token" {
            return Response::ok_json(serde_json::json!({
                "access_token": "ms-access-2",
                "refresh_token": "refresh-2",
                "expires_in": 3600
            }));
        }
        chain_routes(request, "", "mc-new").unwrap_or_else(|| Response::status(404, serde_json::json!({})))
    });
    let observer = Observer::default();
    let info = resolve_auth(
        &HttpClient::new(),
        &LaunchAuth::Microsoft {
            username: "Old".into(),
            uuid: "uuid-old".into(),
            access_token: "stale-token".into(),
            refresh_token: "refresh-1".into(),
            xuid: "xuid-old".into(),
            client_id: "client".into(),
            expires_at: now() + 3600,
        },
        &server.config("client"),
        &AtomicBool::new(false),
        &observer,
    )
    .unwrap();
    assert_eq!(server.count("/token"), 1);
    assert_eq!(info.access_token, "mc-new");
    assert_eq!(info.username, "NewName");
    assert_eq!(info.uuid, "uuid-new");
    assert_eq!(info.xuid, "xuid-42");
}

#[test]
fn missing_access_token_refreshes_and_keeps_old_refresh_when_not_rotated() {
    let server = MockServer::start(|request, _| {
        if request.path == "/token" {
            assert!(request.body.contains("grant_type=refresh_token"));
            return Response::ok_json(serde_json::json!({
                "access_token": "ms-access-2",
                "expires_in": 3600
            }));
        }
        chain_routes(request, "", "mc-new").unwrap_or_else(|| Response::status(404, serde_json::json!({})))
    });
    let auth = MicrosoftAuthenticator::new(HttpClient::new(), server.config("client"));
    let session = auth
        .refresh_session("refresh-keep", &AtomicBool::new(false))
        .unwrap();
    assert_eq!(session.access_token, "mc-new");
    assert_eq!(session.refresh_token, "refresh-keep");
    assert_eq!(session.xuid, "xuid-42");
    assert_eq!(session.expires_in, 86400);
}

#[test]
fn refresh_grant_failure_reports_clear_error() {
    let server = MockServer::start(|request, _| {
        if request.path == "/token" {
            return Response::status(
                400,
                serde_json::json!({
                    "error": "invalid_grant",
                    "error_description": "refresh token expired"
                }),
            );
        }
        Response::status(404, serde_json::json!({}))
    });
    let observer = Observer::default();
    let error = resolve_auth(
        &HttpClient::new(),
        &LaunchAuth::Microsoft {
            username: "Old".into(),
            uuid: "uuid-old".into(),
            access_token: String::new(),
            refresh_token: "expired-refresh".into(),
            xuid: String::new(),
            client_id: "client".into(),
            expires_at: 0,
        },
        &server.config("client"),
        &AtomicBool::new(false),
        &observer,
    )
    .unwrap_err();
    let text = error.to_string();
    assert!(text.contains("Microsoft token refresh failed"), "{text}");
    assert!(text.contains("invalid_grant"), "{text}");
}
