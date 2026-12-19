//! A local HTTP server that records what it receives.
use std::{
    collections::HashMap,
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    sync::{Arc, Mutex},
    thread,
};

#[derive(Clone)]
pub struct Request {
    pub method: String,
    pub target: String,
    headers: HashMap<String, String>,
    pub body: String,
}
impl Request {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).map(String::as_str)
    }
}

/// Status, extra header lines, body.
type Answer = (u16, String, Vec<u8>);
#[derive(Default)]
struct Shared {
    routes: Mutex<HashMap<String, Answer>>,
    seen: Mutex<Vec<Request>>,
}
pub struct Server {
    port: u16,
    shared: Arc<Shared>,
}
impl Server {
    /// The thread ends with the test process.
    pub fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let shared = Arc::new(Shared::default());
        let state = shared.clone();
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let mut reader = BufReader::new(stream);
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 {
                    continue;
                }
                let mut parts = line.split_whitespace().map(String::from);
                let (method, target) = (parts.next().unwrap(), parts.next().unwrap());
                let mut headers = HashMap::new();
                loop {
                    let mut line = String::new();
                    reader.read_line(&mut line).unwrap();
                    let Some((name, value)) = line.trim_end().split_once(':') else {
                        break;
                    };
                    headers.insert(name.to_lowercase(), value.trim().to_string());
                }
                let length = headers
                    .get("content-length")
                    .map_or(0, |n| n.parse().unwrap());
                let mut body = vec![0; length];
                reader.read_exact(&mut body).unwrap();
                let path = target.split('?').next().unwrap().to_string();
                let (status, extra, answer) =
                    state.routes.lock().unwrap().get(&path).cloned().unwrap_or((
                        404,
                        String::new(),
                        b"no route".to_vec(),
                    ));
                let head = format!(
                    "HTTP/1.1 {status} X\r\nContent-Length: {}\r\n{extra}Connection: close\r\n\r\n",
                    answer.len()
                );
                let mut stream = reader.into_inner();
                let is_head = method == "HEAD";
                state.seen.lock().unwrap().push(Request {
                    method,
                    target,
                    headers,
                    body: String::from_utf8(body).unwrap(),
                });
                let _ = stream.write_all(head.as_bytes());
                if !is_head {
                    let _ = stream.write_all(&answer);
                }
            }
        });
        Self { port, shared }
    }
    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }
    pub fn route(&self, path: &str, status: u16, body: impl AsRef<[u8]>) {
        self.set(path, status, String::new(), body.as_ref())
    }
    pub fn redirect(&self, path: &str, to: &str) {
        self.set(path, 302, format!("Location: {to}\r\n"), b"")
    }
    fn set(&self, path: &str, status: u16, extra: String, body: &[u8]) {
        self.shared
            .routes
            .lock()
            .unwrap()
            .insert(path.into(), (status, extra, body.to_vec()));
    }
    pub fn seen(&self) -> Vec<Request> {
        self.shared.seen.lock().unwrap().clone()
    }
    pub fn count(&self) -> usize {
        self.seen().len()
    }
    pub fn last(&self) -> Request {
        self.seen().pop().expect("a request")
    }
}
