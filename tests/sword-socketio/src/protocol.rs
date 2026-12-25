use axum_test::TestServer;
use axum_test::http::Method;
use serde_json::Value;

use crate::test_server;

fn handshake_url() -> &'static str {
    "/socket.io/?EIO=4&transport=polling"
}

async fn open_polling_session(server: &TestServer) -> (String, Value) {
    let response = server.get(handshake_url()).await;
    assert_eq!(response.status_code().as_u16(), 200);

    let body = response.text();
    let json_start = body
        .find('{')
        .unwrap_or_else(|| panic!("handshake response did not contain an open packet: {body:?}"));
    let open: Value = serde_json::from_str(&body[json_start..]).expect("handshake JSON");

    let sid = open["sid"]
        .as_str()
        .expect("handshake open packet should include a sid")
        .to_string();

    assert!(
        open.get("upgrades").is_some(),
        "open packet should include the available upgrades"
    );
    assert!(
        open.get("pingInterval").is_some() && open.get("pingTimeout").is_some(),
        "open packet should include ping timing fields"
    );

    (sid, open)
}

async fn poll_until(server: &TestServer, sid: &str, expected: &str) -> String {
    let url = format!("/socket.io/?EIO=4&transport=polling&sid={sid}");

    for _ in 0..100 {
        let response = tokio::time::timeout(std::time::Duration::from_secs(2), server.get(&url))
            .await
            .expect("polling GET timed out");

        assert_eq!(response.status_code().as_u16(), 200);
        let body = response.text();

        if body.contains(expected) {
            return body;
        }

        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }

    panic!("polling response never contained {expected:?}");
}

#[tokio::test]
async fn preflight_options_returns_configured_cors_headers() {
    let server = test_server();

    let response = server
        .method(Method::OPTIONS, handshake_url())
        .add_header("Origin", "http://localhost:3000")
        .add_header("Access-Control-Request-Method", "POST")
        .add_header(
            "Access-Control-Request-Headers",
            "Content-Type, Authorization",
        )
        .await;

    assert!(
        response.status_code().is_success(),
        "preflight should succeed, got {}",
        response.status_code()
    );

    let headers = response.headers();

    assert_eq!(
        headers
            .get("access-control-allow-origin")
            .and_then(|value| value.to_str().ok()),
        Some("http://localhost:3000")
    );

    let allow_methods = headers
        .get("access-control-allow-methods")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("")
        .to_ascii_lowercase();
    assert!(
        allow_methods.contains("post") && allow_methods.contains("get"),
        "preflight should advertise the configured methods, got {allow_methods:?}"
    );

    let allow_headers = headers
        .get("access-control-allow-headers")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("")
        .to_ascii_lowercase();
    assert!(
        allow_headers.contains("content-type") && allow_headers.contains("authorization"),
        "preflight should advertise the configured headers, got {allow_headers:?}"
    );

    assert_eq!(
        headers
            .get("access-control-allow-credentials")
            .and_then(|value| value.to_str().ok()),
        Some("true")
    );
}

#[tokio::test]
async fn disallowed_origin_is_not_reflected_and_handshake_succeeds() {
    let server = test_server();

    let response = server
        .get(handshake_url())
        .add_header("Origin", "http://evil.example")
        .await;

    assert_eq!(response.status_code().as_u16(), 200);
    assert!(
        response.text().starts_with("0{"),
        "handshake should still return the open packet"
    );

    let headers = response.headers();
    let allow_origin = headers
        .get("access-control-allow-origin")
        .and_then(|value| value.to_str().ok());

    assert_ne!(
        allow_origin,
        Some("http://evil.example"),
        "a disallowed origin must not be reflected"
    );
    assert!(
        allow_origin.is_none() || allow_origin == Some("*"),
        "the CORS layer must not reflect or allow the disallowed origin: {allow_origin:?}"
    );
}

#[tokio::test]
async fn namespace_connect_and_ack_roundtrip_over_polling() {
    let server = test_server();

    let (first_sid, _) = open_polling_session(&server).await;
    let (second_sid, _) = open_polling_session(&server).await;
    assert_ne!(
        first_sid, second_sid,
        "each handshake should create a distinct session"
    );

    let post_url = format!("/socket.io/?EIO=4&transport=polling&sid={first_sid}");

    let connect = server.post(&post_url).text("40/socket,").await;
    assert_eq!(connect.status_code().as_u16(), 200);

    let connected = poll_until(&server, &first_sid, "40/socket,").await;
    assert!(
        connected.contains("\"sid\""),
        "namespace connect packet should include the namespace sid: {connected:?}"
    );

    let event = server.post(&post_url).text("42/socket,1[\"test\"]").await;
    assert_eq!(event.status_code().as_u16(), 200);

    let ack = poll_until(&server, &first_sid, "43/socket,1").await;
    assert!(
        ack.contains("\"response\""),
        "acknowledgement should carry the handler response: {ack:?}"
    );
}
