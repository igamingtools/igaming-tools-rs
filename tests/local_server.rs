//! Runs the real ureq transport against a one-shot server on 127.0.0.1.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use igaming_tools::{Client, Error, Params};

/// Serves one request with the given status line and body; returns the request head.
fn serve_once(status: &'static str, body: &'static str) -> (String, thread::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}/api/v1", listener.local_addr().unwrap());
    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = [0u8; 4096];
        let mut head = Vec::new();
        while !head.windows(4).any(|w| w == b"\r\n\r\n") {
            let n = stream.read(&mut buf).unwrap();
            if n == 0 {
                break;
            }
            head.extend_from_slice(&buf[..n]);
        }
        let answer = format!(
            "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(answer.as_bytes()).unwrap();
        String::from_utf8_lossy(&head).into_owned()
    });
    (base, handle)
}

#[test]
fn list_over_http() {
    let (base, server) = serve_once(
        "200 OK",
        r#"{"next":"http://x/api/v1/providers/?cursor=Y3Vy&search=net","previous":null,"results":[{"slug":"netent"}]}"#,
    );
    let client = Client::new("local-key").with_base_url(base);
    let page = client
        .list_providers(&Params::new().set("search", "net"))
        .unwrap();
    assert_eq!(page.results.len(), 1);
    assert_eq!(page.next_cursor.as_deref(), Some("Y3Vy"));
    let head = server.join().unwrap();
    assert!(head.starts_with("GET /api/v1/providers/?search=net HTTP/1.1"));
    assert!(head.contains("Authorization: Token local-key"));
}

#[test]
fn api_error_over_http() {
    let (base, server) = serve_once("404 Not Found", r#"{"detail":"No Slot matches the given query."}"#);
    let client = Client::new("local-key").with_base_url(base);
    assert_eq!(
        client.get_slot("missing"),
        Err(Error::Api {
            status: 404,
            detail: "No Slot matches the given query.".into()
        })
    );
    server.join().unwrap();
}

#[test]
fn connection_refused_is_http_error() {
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let client = Client::new("k").with_base_url(format!("http://127.0.0.1:{port}/api/v1"));
    assert!(matches!(client.list_news(&Params::new()), Err(Error::Http(_))));
}
