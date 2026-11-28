//! Explicit authenticated loopback transport. No listener in normal launches.
use serde_json::{Value, json};
use std::{
    fs::{self, OpenOptions},
    io::{self, Read, Write},
    net::{TcpListener, TcpStream},
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender},
    },
    time::{Duration, Instant},
};
pub struct Request {
    pub method: String,
    pub params: Value,
    pub reply: Sender<Value>,
    pub expires: Instant,
    pub cancelled: Arc<AtomicBool>,
}
pub struct Server {
    pub requests: Receiver<Request>,
    path: PathBuf,
    token: String,
    stop: Arc<AtomicBool>,
}
impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if fs::read(&self.path)
            .ok()
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
            .is_some_and(|v| v["token"] == self.token)
        {
            let _ = fs::remove_file(&self.path);
        }
    }
}
pub fn start(path: PathBuf) -> io::Result<Server> {
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    listener.set_nonblocking(true)?;
    let mut random = [0; 32];
    getrandom::fill(&mut random).map_err(io::Error::other)?;
    let token = random
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&path)?;
    if let Err(error)=file.write_all(serde_json::to_string(&json!({"host":"127.0.0.1","port":listener.local_addr()?.port(),"token":token,"pid":std::process::id()}))?.as_bytes()){let _=fs::remove_file(&path);return Err(error);}
    let (tx, requests) = mpsc::channel();
    let stop = Arc::new(AtomicBool::new(false));
    let cancelled = stop.clone();
    let key = token.clone();
    let result = std::thread::Builder::new()
        .name("GPUI agent control".into())
        .spawn(move || {
            while !cancelled.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let _ = serve(stream, &key, &tx, &cancelled);
                    }
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(20))
                    }
                    Err(_) => break,
                }
            }
        });
    if let Err(error) = result {
        let _ = fs::remove_file(&path);
        return Err(error);
    }
    Ok(Server {
        requests,
        path,
        token,
        stop,
    })
}
fn serve(
    mut stream: TcpStream,
    token: &str,
    tx: &Sender<Request>,
    stop: &AtomicBool,
) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_millis(200)))?;
    stream.set_write_timeout(Some(Duration::from_secs(3)))?;
    let mut bytes = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut chunk = [0; 4096];
    while Instant::now() < deadline && !stop.load(Ordering::Relaxed) {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                bytes.extend_from_slice(&chunk[..n]);
                if bytes.len() > 1_048_576 {
                    return Err(io::Error::other("Request too large"));
                }
                if bytes.contains(&b'\n') {
                    break;
                }
            }
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) => {}
            Err(e) => return Err(e),
        }
    }
    if stop.load(Ordering::Relaxed) {
        return Ok(());
    }
    let value = serde_json::from_slice::<Value>(&bytes).unwrap_or(Value::Null);
    let id = value.get("id").cloned().unwrap_or(Value::Null);
    let mut response = if value["token"].as_str() != Some(token) {
        error("authentication failed")
    } else if let Some(method) = value["method"].as_str() {
        let (reply, rx) = mpsc::channel();
        let cancelled = Arc::new(AtomicBool::new(false));
        let expires = Instant::now() + Duration::from_secs(45);
        if tx
            .send(Request {
                method: method.into(),
                params: value.get("params").cloned().unwrap_or(json!({})),
                reply,
                expires,
                cancelled: cancelled.clone(),
            })
            .is_err()
        {
            error("Polymath closed")
        } else {
            loop {
                match rx.recv_timeout(Duration::from_millis(200)) {
                    Ok(response) => break response,
                    Err(mpsc::RecvTimeoutError::Disconnected) => break error("Polymath closed"),
                    _ => {
                        if Instant::now() >= expires || stop.load(Ordering::Relaxed) {
                            cancelled.store(true, Ordering::Relaxed);
                            break error(
                                "Request timed out or application closed; inspect current state before retrying",
                            );
                        }
                    }
                }
            }
        }
    } else {
        error("missing method")
    };
    response["id"] = id;
    writeln!(stream, "{response}")
}
pub fn ok(result: Value) -> Value {
    json!({"ok":true,"result":result})
}
pub fn error(error: impl std::fmt::Display) -> Value {
    json!({"ok":false,"error":error.to_string()})
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn endpoint_is_private_and_existing_endpoint_is_never_overwritten() {
        let path = std::env::temp_dir().join(format!("gpui-control-{}.json", std::process::id()));
        let server = start(path.clone()).unwrap();
        let before = fs::read(&path).unwrap();
        assert!(start(path.clone()).is_err());
        assert_eq!(fs::read(&path).unwrap(), before);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(&path).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        drop(server);
        assert!(!path.exists());
    }
    #[test]
    fn wrong_token_never_reaches_ui_queue() {
        let path = std::env::temp_dir().join(format!("gpui-auth-{}.json", std::process::id()));
        let server = start(path.clone()).unwrap();
        let endpoint: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        let mut stream =
            TcpStream::connect(("127.0.0.1", endpoint["port"].as_u64().unwrap() as u16)).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        writeln!(stream, "{}", json!({"token":"wrong","method":"app.quit"})).unwrap();
        let mut reply = String::new();
        stream.read_to_string(&mut reply).unwrap();
        assert_eq!(serde_json::from_str::<Value>(&reply).unwrap()["ok"], false);
        assert!(server.requests.try_recv().is_err());
    }
}
