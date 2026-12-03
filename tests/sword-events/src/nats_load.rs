use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serial_test::serial;

use sword::events::*;
use sword::prelude::*;
use sword::web::*;

use crate::ConcurrencyProbe;

#[cfg(test)]
use crate::{BASE, WEB_ADDR, start_app};

#[cfg(test)]
const NATS_TOKEN_LOAD: &str = r#"
[events]
concurrency = 4

[events.nats]
url = "nats://localhost:4223"

[events.nats.auth]
token = "secret-token"
"#;

#[event(key = "load.nats")]
#[derive(Clone, Serialize, Deserialize)]
pub struct LoadEvent {
    pub id: usize,
    pub delay_ms: u64,
}

#[controller(kind = Controller::Events, transport = EventTransport::Nats)]
pub struct LoadHandler {
    probe: Arc<ConcurrencyProbe>,
}

impl LoadHandler {
    #[subscribe(key = "load.nats")]
    async fn on_load(&self, event: &LoadEvent) -> EventHandlerResult<()> {
        self.probe.enter();
        tokio::time::sleep(Duration::from_millis(event.delay_ms)).await;
        self.probe.record_hit();
        self.probe.leave();

        Ok(())
    }
}

#[controller(kind = Controller::Web, path = "/load")]
pub struct LoadController {
    publisher: Arc<NatsEventPublisher>,
    probe: Arc<ConcurrencyProbe>,
}

impl LoadController {
    #[post("/http")]
    async fn http(&self) -> WebResult {
        tokio::time::sleep(Duration::from_millis(2)).await;

        Ok(JsonResponse::Ok().message("ok"))
    }

    #[post("/publish")]
    async fn publish(&self) -> WebResult {
        self.publish_with_delay(2).await
    }

    #[post("/publish-slow")]
    async fn publish_slow(&self) -> WebResult {
        self.publish_with_delay(50).await
    }

    #[post("/slow")]
    async fn slow(&self) -> WebResult {
        tokio::time::sleep(Duration::from_secs(5)).await;

        Ok(JsonResponse::Ok().message("slow"))
    }

    #[get("/stats")]
    async fn stats(&self) -> String {
        self.probe.hits().to_string()
    }

    #[get("/max")]
    async fn max(&self) -> String {
        self.probe.max().to_string()
    }

    async fn publish_with_delay(&self, delay_ms: u64) -> WebResult {
        self.publisher
            .publish(LoadEvent { id: 1, delay_ms })
            .await
            .map_err(|error| JsonResponse::InternalServerError().message(error.to_string()))?;

        Ok(JsonResponse::Ok().message("published"))
    }
}

#[tokio::test]
#[serial]
#[ignore = "requires the NATS test server from tests/sword-events/nats/run.sh"]
async fn nats_and_web_handle_load_together() {
    let server = start_app(&format!("{BASE}{NATS_TOKEN_LOAD}")).await;
    let client = reqwest::Client::new();

    // The publisher exists as soon as its provider is built, but the NATS
    // client connects inside the events engine. Retry until a publish succeeds
    // so the load does not start before the transport is ready.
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

        tokio::time::sleep(Duration::from_millis(25)).await;
    }

    assert!(ready, "the NATS publisher did not become ready");

    let mut http_tasks = Vec::new();
    for _ in 0..50 {
        let client = client.clone();
        http_tasks.push(tokio::spawn(async move {
            client
                .post(format!("http://{WEB_ADDR}/load/http"))
                .send()
                .await
                .map(|response| response.status().is_success())
                .unwrap_or(false)
        }));
    }

    let mut publish_tasks = Vec::new();
    for _ in 0..200 {
        let client = client.clone();
        publish_tasks.push(tokio::spawn(async move {
            client
                .post(format!("http://{WEB_ADDR}/load/publish"))
                .send()
                .await
                .map(|response| response.status().is_success())
                .unwrap_or(false)
        }));
    }

    for task in http_tasks {
        assert!(task.await.expect("http task"), "an HTTP request failed");
    }

    for task in publish_tasks {
        assert!(task.await.expect("publish task"), "an event publish failed");
    }

    let expected = 200;
    let mut hits = 0;
    for _ in 0..400 {
        hits = client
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

        if hits >= expected {
            break;
        }

        tokio::time::sleep(Duration::from_millis(25)).await;
    }

    assert!(hits >= expected, "processed {hits} of {expected} events");

    let max = client
        .get(format!("http://{WEB_ADDR}/load/max"))
        .send()
        .await
        .expect("max request")
        .text()
        .await
        .expect("max body")
        .trim()
        .parse::<usize>()
        .unwrap_or(0);

    assert!(
        max >= 2,
        "handlers did not overlap, max concurrency was {max}"
    );
    assert!(
        max <= 4,
        "handlers exceeded the configured concurrency: {max}"
    );

    server.abort();
}
