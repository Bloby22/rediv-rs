//! Live server integration tests: real sockets, real file changes.
#![cfg(feature = "cli")]

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rediv::cli::server::{Server, WatchConfig};

fn fixture() -> PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after epoch")
        .as_nanos();
    let root = std::env::temp_dir().join(format!("rediv-live-{unique}"));
    std::fs::create_dir_all(root.join("pkg")).expect("fixture dirs");
    std::fs::write(
        root.join("index.html"),
        "<!doctype html><html><body><h1>VJ Scut</h1></body></html>",
    )
    .expect("index");
    std::fs::write(root.join("pkg/app.js"), "export default 1;").expect("js");
    root
}

fn get(address: std::net::SocketAddr, path: &str) -> String {
    let mut stream = TcpStream::connect(address).expect("connect");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    write!(stream, "GET {path} HTTP/1.1\r\nHost: localhost\r\n\r\n").expect("request");
    let mut response = String::new();
    stream.read_to_string(&mut response).expect("response");
    response
}

#[test]
fn serves_files_injects_live_reload_and_falls_back_for_spa_routes() {
    let root = fixture();
    let server = Server::new("127.0.0.1:0".parse().expect("address"));
    let handle = server.start(&root, None).expect("start server");
    let address = handle.address();

    let index = get(address, "/");
    assert!(index.contains("200 OK"), "{index}");
    assert!(index.contains("VJ Scut"));
    assert!(
        index.contains("/__rediv/livereload"),
        "live-reload client must be injected: {index}"
    );
    assert!(index.contains("Cache-Control: no-store"));

    // Client-side route: extensionless paths get the SPA shell.
    let route = get(address, "/credits/jaebae?ref=nav");
    assert!(route.contains("VJ Scut"), "{route}");

    // A missing asset is a real 404, not HTML in disguise.
    let missing = get(address, "/pkg/missing.js");
    assert!(missing.contains("404"), "{missing}");
    assert!(!missing.contains("VJ Scut"));

    let script = get(address, "/pkg/app.js?v=2");
    assert!(script.contains("text/javascript"), "{script}");
    assert!(script.contains("export default 1;"));

    // Path traversal is refused, also percent-encoded.
    assert!(get(address, "/../secret.txt").contains("403"));
    assert!(get(address, "/%2e%2e/secret.txt").contains("403"));

    handle.shutdown();
    std::fs::remove_dir_all(root).expect("cleanup");
}

#[test]
fn file_change_pushes_a_reload_event_to_connected_browsers() {
    let root = fixture();
    let server = Server::new("127.0.0.1:0".parse().expect("address"));
    let mut watch = WatchConfig::new(root.clone(), Arc::new(|_changed| Ok(())));
    watch.poll_interval = Duration::from_millis(50);
    let handle = server.start(&root, Some(watch)).expect("start server");

    // Connect like the injected EventSource does.
    let mut stream = TcpStream::connect(handle.address()).expect("connect");
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .expect("timeout");
    write!(
        stream,
        "GET /__rediv/livereload HTTP/1.1\r\nHost: localhost\r\n\r\n"
    )
    .expect("request");

    let mut received = String::new();
    let mut buffer = [0_u8; 1024];
    // Read until the connected event arrives, then edit a file.
    while !received.contains("event: connected") {
        let count = stream.read(&mut buffer).expect("read connected");
        assert!(count > 0, "stream closed early: {received}");
        received.push_str(&String::from_utf8_lossy(&buffer[..count]));
    }
    assert!(received.contains("text/event-stream"), "{received}");

    std::thread::sleep(Duration::from_millis(120));
    std::fs::write(
        root.join("index.html"),
        "<!doctype html><html><body><h1>edited</h1></body></html>",
    )
    .expect("edit file");

    while !received.contains("event: reload") {
        let count = stream.read(&mut buffer).expect("read reload");
        assert!(count > 0, "stream closed before reload: {received}");
        received.push_str(&String::from_utf8_lossy(&buffer[..count]));
    }

    // And the edited page is what the server now hands out.
    assert!(get(handle.address(), "/").contains("edited"));

    handle.shutdown();
    std::fs::remove_dir_all(root).expect("cleanup");
}

#[test]
fn failed_rebuild_pushes_an_error_overlay_instead_of_reloading() {
    let root = fixture();
    let server = Server::new("127.0.0.1:0".parse().expect("address"));
    let handle = server.start(&root, None).expect("start server");

    let mut stream = TcpStream::connect(handle.address()).expect("connect");
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .expect("timeout");
    write!(
        stream,
        "GET /__rediv/livereload HTTP/1.1\r\nHost: localhost\r\n\r\n"
    )
    .expect("request");
    let mut received = String::new();
    let mut buffer = [0_u8; 1024];
    while !received.contains("event: connected") {
        let count = stream.read(&mut buffer).expect("read connected");
        received.push_str(&String::from_utf8_lossy(&buffer[..count]));
    }

    handle.notify_error("error[E0308]: mismatched types\n  --> src/main.rsx:3");
    while !received.contains("event: build-error") {
        let count = stream.read(&mut buffer).expect("read error event");
        assert!(count > 0, "stream closed early: {received}");
        received.push_str(&String::from_utf8_lossy(&buffer[..count]));
    }
    assert!(received.contains("data: error[E0308]: mismatched types"));
    assert!(received.contains("data:   --> src/main.rsx:3"));

    handle.shutdown();
    std::fs::remove_dir_all(root).expect("cleanup");
}
