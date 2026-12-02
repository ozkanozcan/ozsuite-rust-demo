#![allow(dead_code)]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::OnceLock;

use laravel::testing::prelude::*;

/// The token Cloudflare's Turnstile test widget submits.
pub const TURNSTILE_TOKEN: &str = "XXXX.DUMMY.TOKEN.XXXX";

/// A local stand-in for Cloudflare's siteverify that accepts every token, so tests never touch the network.
pub fn siteverify_url() -> &'static str {
    static URL: OnceLock<String> = OnceLock::new();

    URL.get_or_init(|| {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a free local port");
        let url = format!("http://{}/siteverify", listener.local_addr().expect("a local address"));

        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                answer(stream);
            }
        });

        url
    })
}

fn answer(mut stream: std::net::TcpStream) {
    let mut reader = BufReader::new(stream.try_clone().expect("a cloneable stream"));
    let mut length = 0;
    let mut line = String::new();

    while reader.read_line(&mut line).is_ok_and(|read| read > 2) {
        if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            length = value.trim().parse().unwrap_or(0);
        }
        line.clear();
    }

    let mut body = vec![0; length];
    let _ = reader.read_exact(&mut body);

    let json = r#"{"success":true,"challenge_ts":"2026-12-02T00:00:00Z","hostname":"localhost","error-codes":[]}"#;
    let _ = write!(
        stream,
        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{json}",
        json.len()
    );
}

/// The test application with Turnstile pointed at the local siteverify.
pub fn app() -> Application {
    app::testing::configure()
        .with_envs([
            ("CAPTCHA_DRIVER", "turnstile"),
            ("CAPTCHA_SITE_KEY", app::TURNSTILE_TEST_SITE_KEY),
            ("CAPTCHA_SECRET", app::TURNSTILE_TEST_SECRET),
            ("CAPTCHA_VERIFY_URL", siteverify_url()),
        ])
        .create()
}

/// The test application with the demo posts and the seeded redirect rule.
pub fn seeded_app() -> Application {
    app::testing::configure().seed(app::seeders::database).create()
}
