#![cfg(unix)]

use std::process::{Child, Command, Stdio};
use std::time::Duration;

use serial_test::serial;
use tokio::net::TcpStream;
use tokio::time::sleep;

const WEB_ADDR: &str = "127.0.0.1:8084";

const CONFIG: &str = r#"
[application]

[web]
host = "127.0.0.1"
port = 8084

[events]
concurrency = 4

[events.nats]
url = "nats://localhost:4223"

[events.nats.auth]
token = "secret-token"
"#;

struct ChildGuard(Child);

impl Drop for ChildGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

async fn wait_for_web() {
    for _ in 0..200 {
        if TcpStream::connect(WEB_ADDR).await.is_ok() {
            return;
        }

        sleep(Duration::from_millis(25)).await;
    }

    panic!("web server did not become ready");
}

#[tokio::test]
#[serial]
#[ignore = "requires the NATS test server from tests/sword-events/nats/run.sh"]
async fn restart_cuts_in_flight_requests_and_pending_events() {
    let binary = env!("CARGO_BIN_EXE_nats_web_app");
    let child = Command::new(binary)
        .env("APP_CONFIG", CONFIG)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn the test application");

    let mut child = ChildGuard(child);
    wait_for_web().await;

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .expect("http client");

    // The publisher exists before the NATS client connects. A successful
    // publish means the transport is ready for the rest of the scenario.
    let mut ready = false;
    for _ in 0..200 {
        let response = client
            .post(format!("http://{WEB_ADDR}/load/publish"))
            .send()
            .await;

        if response
            .map(|response| response.status().is_success())
            .unwrap_or(false)
        {
            ready = true;
            break;
        }

        sleep(Duration::from_millis(25)).await;
    }

    assert!(ready, "the NATS publisher did not become ready");

    let mut slow_requests = Vec::new();
    for _ in 0..10 {
        let client = client.clone();
        slow_requests.push(tokio::spawn(async move {
            client
                .post(format!("http://{WEB_ADDR}/load/slow"))
                .send()
                .await
                .map(|response| response.status().is_success())
                .unwrap_or(false)
        }));
    }

    sleep(Duration::from_millis(300)).await;

    // Each event sleeps 50 ms in the handler. With four permits, most of these
    // events are still pending when the process receives SIGTERM.
    let mut publish_requests = Vec::new();
    for _ in 0..100 {
        let client = client.clone();
        publish_requests.push(tokio::spawn(async move {
            client
                .post(format!("http://{WEB_ADDR}/load/publish-slow"))
                .send()
                .await
                .map(|response| response.status().is_success())
                .unwrap_or(false)
        }));
    }

    for request in publish_requests {
        assert!(
            request.await.expect("publish task"),
            "an event publish failed before shutdown"
        );
    }

    sleep(Duration::from_millis(300)).await;

    let processed: usize = client
        .get(format!("http://{WEB_ADDR}/load/stats"))
        .send()
        .await
        .expect("stats request")
        .text()
        .await
        .expect("stats body")
        .trim()
        .parse()
        .unwrap_or(0);

    let status = Command::new("kill")
        .arg("-TERM")
        .arg(child.0.id().to_string())
        .status()
        .expect("send SIGTERM");

    assert!(status.success(), "could not send SIGTERM");

    let exit = tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            if let Some(status) = child.0.try_wait().expect("wait for the application") {
                break status;
            }

            sleep(Duration::from_millis(25)).await;
        }
    })
    .await
    .expect("the application did not exit after SIGTERM");

    assert!(exit.success(), "the application exited with {exit:?}");

    let mut succeeded = 0;
    for request in slow_requests {
        if request.await.expect("slow request task") {
            succeeded += 1;
        }
    }

    assert_eq!(succeeded, 0, "in-flight requests were not cut");

    // One extra event comes from the readiness probe.
    assert!(
        processed < 101,
        "pending events were drained before shutdown: {processed} processed"
    );
}
