//! Shared update-test helpers: a tiny local HTTP server and temporary directories.
#![allow(missing_docs)]

use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

pub struct MockRoute {
    pub status: u16,
    pub body: Vec<u8>,
}

impl MockRoute {
    pub fn ok(body: impl Into<Vec<u8>>) -> Self {
        MockRoute {
            status: 200,
            body: body.into(),
        }
    }
}

pub struct MockServer {
    base_url: String,
    stopped: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
    requests: Arc<Mutex<Vec<String>>>,
}

impl MockServer {
    pub fn start(build: impl FnOnce(&str) -> HashMap<String, MockRoute>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
        let address = listener.local_addr().expect("mock server address");
        let _ = listener.set_nonblocking(true);
        let base_url = format!("http://{address}");
        let routes = build(&base_url);
        let stopped = Arc::new(AtomicBool::new(false));
        let requests = Arc::new(Mutex::new(Vec::new()));
        let thread_stopped = Arc::clone(&stopped);
        let thread_requests = Arc::clone(&requests);
        let worker = thread::spawn(move || {
            while !thread_stopped.load(Ordering::SeqCst) {
                let Ok((mut socket, _)) = listener.accept() else {
                    thread::sleep(Duration::from_millis(2));
                    continue;
                };
                let _ = socket.set_nonblocking(false);
                let _ = socket.set_read_timeout(Some(Duration::from_secs(5)));
                let mut raw = Vec::new();
                {
                    let mut reader = BufReader::new(&socket);
                    loop {
                        let mut line = Vec::new();
                        match reader.read_until(b'\n', &mut line) {
                            Ok(0) | Err(_) => break,
                            Ok(_) => {
                                let end_of_head = line == b"\r\n" || line == b"\n";
                                raw.extend_from_slice(&line);
                                if end_of_head {
                                    break;
                                }
                            }
                        }
                    }
                }
                let request = String::from_utf8_lossy(&raw).into_owned();
                thread_requests.lock().unwrap().push(request.clone());
                let target = request.split_whitespace().nth(1).unwrap_or("/");
                let (status, body) = match routes.get(target) {
                    Some(route) => (route.status, route.body.clone()),
                    None => (404, b"missing route".to_vec()),
                };
                let headers = format!(
                    "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = socket.write_all(headers.as_bytes());
                let _ = socket.write_all(&body);
                let _ = socket.flush();
            }
        });
        MockServer {
            base_url,
            stopped,
            worker: Some(worker),
            requests,
        }
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub fn requests(&self) -> Vec<String> {
        self.requests.lock().unwrap().clone()
    }
}

impl Drop for MockServer {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::SeqCst);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

pub struct TempDir {
    path: PathBuf,
}

impl TempDir {
    pub fn new(prefix: &str) -> Self {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let path = std::env::temp_dir().join(format!("{prefix}-{}-{stamp}", std::process::id()));
        fs::create_dir_all(&path).expect("create temp dir");
        TempDir { path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
