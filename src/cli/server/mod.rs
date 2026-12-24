//! Local live server: static files, SPA fallback and live reload.
//!
//! One thread per connection (a held-open live-reload stream must
//! never block page loads), plain `std` networking, no dependencies.
//! This is a development tool, not a production server: it binds to
//! loopback by default and sends `Cache-Control: no-store` so the
//! browser always sees the latest build.

pub mod livereload;
pub mod overlay;
pub mod spa_fallback;
pub mod watcher;

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::error::Result;

/// What to do when watched files change.
pub type ChangeHandler = Arc<dyn Fn(&[PathBuf]) -> Result<()> + Send + Sync>;

/// File watching attached to a running server.
#[derive(Clone)]
pub struct WatchConfig {
    /// Directory tree to watch (the project root for `dev`, the
    /// served directory for `serve --watch`).
    pub root: PathBuf,
    /// Extra directory names to ignore, on top of
    /// [`watcher::IGNORED_DIRECTORIES`] (for example `dist`).
    pub ignore: Vec<String>,
    /// Called once per debounced batch of changes. `Ok` reloads the
    /// browser; `Err` shows the message in the error overlay instead.
    pub on_change: ChangeHandler,
    pub poll_interval: Duration,
}

impl WatchConfig {
    pub fn new(root: impl Into<PathBuf>, on_change: ChangeHandler) -> Self {
        Self {
            root: root.into(),
            ignore: Vec::new(),
            on_change,
            poll_interval: Duration::from_millis(250),
        }
    }
}

/// Connected live-reload browsers.
#[derive(Default)]
struct Clients {
    senders: Mutex<Vec<Sender<String>>>,
}

impl Clients {
    fn register(&self) -> Receiver<String> {
        let (sender, receiver) = std::sync::mpsc::channel();
        self.senders
            .lock()
            .expect("live-reload clients lock")
            .push(sender);
        receiver
    }

    fn broadcast(&self, event: String) {
        let mut senders = self.senders.lock().expect("live-reload clients lock");
        senders.retain(|sender| sender.send(event.clone()).is_ok());
    }
}

/// A running server. Dropping or shutting down the handle stops the
/// accept loop and the watcher thread.
pub struct ServerHandle {
    address: SocketAddr,
    clients: Arc<Clients>,
    shutdown: Arc<AtomicBool>,
}

impl ServerHandle {
    /// The address actually bound (useful with port `0`).
    pub fn address(&self) -> SocketAddr {
        self.address
    }

    pub fn url(&self) -> String {
        format!("http://{}", self.address)
    }

    /// Tell every connected browser to reload.
    pub fn reload(&self) {
        self.clients
            .broadcast(livereload::format_event("reload", ""));
    }

    /// Show a build error overlay in every connected browser.
    pub fn notify_error(&self, message: &str) {
        self.clients
            .broadcast(overlay::OverlayError::new(message).to_event());
    }

    pub fn shutdown(&self) {
        self.shutdown.store(true, Ordering::Release);
        // Wake the accept loop so it notices the flag.
        let _ = TcpStream::connect(self.address);
    }
}

impl Drop for ServerHandle {
    fn drop(&mut self) {
        self.shutdown();
    }
}

pub struct Server {
    pub address: SocketAddr,
    /// Inject the live-reload client into HTML and serve the event
    /// stream. Watching additionally needs a [`WatchConfig`].
    pub live_reload: bool,
}

impl Server {
    pub fn new(address: SocketAddr) -> Self {
        Self {
            address,
            live_reload: true,
        }
    }

    /// Start serving `root` in background threads.
    pub fn start(&self, root: &Path, watch: Option<WatchConfig>) -> Result<ServerHandle> {
        let root = root.canonicalize().map_err(|error| {
            crate::error::Error::new(format!("cannot serve {}: {error}", root.display()))
        })?;
        let listener = TcpListener::bind(self.address).map_err(|error| {
            crate::error::Error::new(format!(
                "cannot bind {}: {error} (is another server running? try --port <other>)",
                self.address
            ))
        })?;
        let address = listener.local_addr()?;
        let clients = Arc::new(Clients::default());
        let shutdown = Arc::new(AtomicBool::new(false));

        if let Some(watch) = watch {
            let clients = Arc::clone(&clients);
            let shutdown = Arc::clone(&shutdown);
            // Taken here, not on the thread, so that an edit made right
            // after `start` returns counts as a change.
            match watcher::snapshot(&watch.root, &ignored_directories(&watch)) {
                Ok(snapshot) => {
                    std::thread::spawn(move || watch_loop(watch, snapshot, clients, shutdown));
                }
                Err(error) => {
                    eprintln!("rediv: cannot watch {}: {error}", watch.root.display());
                }
            }
        }

        let live_reload = self.live_reload;
        let accept_clients = Arc::clone(&clients);
        let accept_shutdown = Arc::clone(&shutdown);
        std::thread::spawn(move || {
            for connection in listener.incoming() {
                if accept_shutdown.load(Ordering::Acquire) {
                    break;
                }
                let Ok(stream) = connection else { continue };
                let root = root.clone();
                let clients = Arc::clone(&accept_clients);
                std::thread::spawn(move || {
                    let _ = handle_connection(stream, &root, live_reload, &clients);
                });
            }
        });

        Ok(ServerHandle {
            address,
            clients,
            shutdown,
        })
    }

    /// Serve `root` in the foreground until the process is stopped
    /// (Ctrl+C). This is what `rediv dev` and `rediv serve` run.
    pub fn serve(&self, root: &Path) -> Result<()> {
        self.serve_with_watch(root, None)
    }

    pub fn serve_with_watch(&self, root: &Path, watch: Option<WatchConfig>) -> Result<()> {
        let handle = self.start(root, watch)?;
        println!("  Local:   {}", handle.url());
        println!("  Press Ctrl+C to stop.");
        // Park forever; Ctrl+C ends the process. The handle is kept
        // alive here so its Drop does not stop the server.
        loop {
            std::thread::sleep(Duration::from_secs(3600));
        }
    }
}

fn ignored_directories(watch: &WatchConfig) -> Vec<&str> {
    let mut ignored: Vec<&str> = watcher::IGNORED_DIRECTORIES.to_vec();
    ignored.extend(watch.ignore.iter().map(String::as_str));
    ignored
}

fn watch_loop(
    watch: WatchConfig,
    mut previous: watcher::Snapshot,
    clients: Arc<Clients>,
    shutdown: Arc<AtomicBool>,
) {
    let ignored = ignored_directories(&watch);
    while !shutdown.load(Ordering::Acquire) {
        std::thread::sleep(watch.poll_interval);
        let changes = match watcher::changed_files(&watch.root, &mut previous, &ignored) {
            Ok(changes) if !changes.is_empty() => changes,
            Ok(_) => continue,
            Err(error) => {
                eprintln!("rediv: watch error: {error}");
                continue;
            }
        };
        // Debounce: editors often write several files (or one file in
        // several steps) for a single save.
        std::thread::sleep(Duration::from_millis(200));
        let _ = watcher::changed_files(&watch.root, &mut previous, &ignored);
        let paths: Vec<PathBuf> = changes.into_iter().map(|change| change.path).collect();
        for path in &paths {
            println!("  changed: {}", path.display());
        }
        match (watch.on_change)(&paths) {
            Ok(()) => clients.broadcast(livereload::format_event("reload", "")),
            Err(error) => {
                eprintln!("rediv: {error}");
                clients.broadcast(overlay::OverlayError::new(error.message).to_event());
            }
        }
        // The handler (a rebuild) may have touched watched files;
        // resync so its own output does not retrigger it.
        if let Ok(snapshot) = watcher::snapshot(&watch.root, &ignored) {
            previous = snapshot;
        }
    }
}

fn handle_connection(
    mut stream: TcpStream,
    root: &Path,
    live_reload: bool,
    clients: &Clients,
) -> Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    let mut request = Vec::with_capacity(4096);
    let mut buffer = [0_u8; 4096];
    while !request.windows(4).any(|window| window == b"\r\n\r\n") && request.len() < 16_384 {
        let count = stream.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        request.extend_from_slice(&buffer[..count]);
    }
    let request = String::from_utf8_lossy(&request);
    let mut parts = request
        .lines()
        .next()
        .unwrap_or_default()
        .split_whitespace();
    let method = parts.next().unwrap_or_default();
    let raw_path = parts.next().unwrap_or("/");

    if method != "GET" && method != "HEAD" {
        return respond(
            &mut stream,
            405,
            "Method Not Allowed",
            "text/plain",
            b"",
            false,
        );
    }

    // Strip query and fragment, then percent-decode (`%20`, UTF-8…).
    let path = raw_path.split(['?', '#']).next().unwrap_or("/");
    let decoded = percent_decode(path);

    if live_reload && decoded == livereload::ENDPOINT {
        return serve_event_stream(&mut stream, clients);
    }

    // Refuse path traversal instead of letting it fall back to index.
    if decoded.split('/').any(|segment| segment == "..") {
        return respond(
            &mut stream,
            403,
            "Forbidden",
            "text/plain",
            b"forbidden",
            method == "HEAD",
        );
    }

    let relative = Path::new(decoded.trim_start_matches('/'));
    let target = spa_fallback::resolve(root, relative);
    match std::fs::read(&target) {
        Ok(mut body) => {
            let mime = content_type(&target);
            if live_reload && mime.starts_with("text/html") {
                if let Ok(html) = String::from_utf8(body.clone()) {
                    body = livereload::inject(&html).into_bytes();
                }
            }
            respond(&mut stream, 200, "OK", mime, &body, method == "HEAD")
        }
        Err(_) => respond(
            &mut stream,
            404,
            "Not Found",
            "text/plain; charset=utf-8",
            b"404 not found",
            method == "HEAD",
        ),
    }
}

fn serve_event_stream(stream: &mut TcpStream, clients: &Clients) -> Result<()> {
    stream.set_read_timeout(None)?;
    // Register before announcing the connection, so that nothing sent
    // once the browser knows it is connected can be missed.
    let receiver = clients.register();
    stream.write_all(
        b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\nConnection: keep-alive\r\n\r\nretry: 1000\n\n",
    )?;
    stream.write_all(livereload::format_event("connected", "").as_bytes())?;
    stream.flush()?;
    loop {
        match receiver.recv_timeout(Duration::from_secs(15)) {
            Ok(event) => {
                stream.write_all(event.as_bytes())?;
                stream.flush()?;
            }
            // Heartbeat comment keeps proxies and the browser from
            // treating the stream as dead.
            Err(RecvTimeoutError::Timeout) => {
                stream.write_all(b": heartbeat\n\n")?;
                stream.flush()?;
            }
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
        }
    }
}

fn respond(
    stream: &mut TcpStream,
    status: u16,
    reason: &str,
    mime: &str,
    body: &[u8],
    head_only: bool,
) -> Result<()> {
    let header = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    if !head_only {
        stream.write_all(body)?;
    }
    stream.flush()?;
    Ok(())
}

fn percent_decode(path: &str) -> String {
    let bytes = path.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let (Some(high), Some(low)) = (
                char::from(bytes[index + 1]).to_digit(16),
                char::from(bytes[index + 2]).to_digit(16),
            )
        {
            decoded.push((high * 16 + low) as u8);
            index += 3;
        } else {
            decoded.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

fn content_type(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("html" | "htm") => "text/html; charset=utf-8",
        Some("js" | "mjs") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json" | "map") => "application/json; charset=utf-8",
        Some("wasm") => "application/wasm",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("avif") => "image/avif",
        Some("ico") => "image/x-icon",
        Some("txt" | "md") => "text/plain; charset=utf-8",
        Some("mp3") => "audio/mpeg",
        Some("mp4") => "video/mp4",
        Some("woff2") => "font/woff2",
        Some("woff") => "font/woff",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::percent_decode;

    #[test]
    fn percent_decodes_paths() {
        assert_eq!(percent_decode("/my%20page"), "/my page");
        assert_eq!(percent_decode("/%2e%2e/secret"), "/../secret");
        assert_eq!(percent_decode("/plain"), "/plain");
        assert_eq!(percent_decode("/100%"), "/100%");
    }
}
