//! Local development server and file watching.

pub mod livereload;
pub mod overlay;
pub mod spa_fallback;
pub mod watcher;

use std::io::{Read, Write};
use std::net::SocketAddr;
use std::net::TcpListener;
use std::path::Path;

use crate::error::Result;

pub struct Server {
    pub address: SocketAddr,
}

impl Server {
    pub fn serve(&self, root: &Path) -> Result<()> {
        let root = root.canonicalize()?;
        let listener = TcpListener::bind(self.address)?;
        for connection in listener.incoming() {
            let mut stream = connection?;
            let mut request = [0_u8; 8192];
            let count = stream.read(&mut request)?;
            let request = String::from_utf8_lossy(&request[..count]);
            let path = request
                .lines()
                .next()
                .and_then(|line| line.split_whitespace().nth(1))
                .unwrap_or("/");
            let path = Path::new(path.trim_start_matches('/'));
            let target = crate::cli::server::spa_fallback::resolve(&root, path);
            let response = match std::fs::read(&target) {
                Ok(body) => {
                    let mime = content_type(&target);
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    )
                    .into_bytes()
                    .into_iter()
                    .chain(body)
                    .collect::<Vec<_>>()
                }
                Err(_) => {
                    b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                        .to_vec()
                }
            };
            stream.write_all(&response)?;
        }
        Ok(())
    }
}

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|ext| ext.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("wasm") => "application/wasm",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        _ => "application/octet-stream",
    }
}
