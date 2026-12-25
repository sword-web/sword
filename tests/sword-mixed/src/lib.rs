//! Verifies that a web server and a gRPC server can run together in the same
//! application (they used to be mutually exclusive).

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serial_test::serial;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio_stream::StreamExt;

    use sword::grpc::{GrpcResponse, GrpcResult, Request, async_trait};
    use sword::prelude::*;
    use sword::web::{JsonResponse, WebResult, get, post};

    const WEB_ADDR: &str = "127.0.0.1:8082";
    const GRPC_ADDR: &str = "http://127.0.0.1:50052";

    pub mod proto {
        tonic::include_proto!("ping");
    }

    use self::proto::ping_service_server::{PingService, PingServiceServer};
    use self::proto::{EchoReply, EchoRequest, PingReply, PingRequest};

    // ---- gRPC controller ----------------------------------------------------

    #[controller(kind = Controller::Grpc, server = PingServiceServer)]
    struct PingController;

    #[async_trait]
    impl PingService for PingController {
        async fn ping(&self, _: Request<PingRequest>) -> GrpcResult<PingReply> {
            Ok(GrpcResponse::message(PingReply {
                message: "pong".to_string(),
            }))
        }

        async fn echo(&self, request: Request<EchoRequest>) -> GrpcResult<EchoReply> {
            let header = request
                .metadata()
                .get("x-test-header")
                .and_then(|value| value.to_str().ok())
                .map(str::to_string);
            let message = request.into_inner().message;

            if message.is_empty() {
                return Err(sword::grpc::Status::invalid_argument(
                    "message must not be empty",
                ));
            }

            let message = match header {
                Some(header) => format!("{message}:{header}"),
                None => message,
            };

            Ok(GrpcResponse::message(EchoReply { message }))
        }

        type PingStreamStream = sword::grpc::GrpcStream<PingReply>;

        async fn ping_stream(&self, _: Request<PingRequest>) -> GrpcResult<Self::PingStreamStream> {
            let replies = (1..=3).map(|index| {
                Ok(PingReply {
                    message: format!("pong-{index}"),
                })
            });
            Ok(GrpcResponse::stream(tokio_stream::iter(replies)))
        }

        async fn ping_collect(
            &self,
            request: Request<tonic::Streaming<PingRequest>>,
        ) -> GrpcResult<PingReply> {
            let mut stream = request.into_inner();
            let mut count = 0;

            while stream.message().await?.is_some() {
                count += 1;
            }

            Ok(GrpcResponse::message(PingReply {
                message: format!("collected {count}"),
            }))
        }

        type PingChatStream = sword::grpc::GrpcStream<PingReply>;

        async fn ping_chat(
            &self,
            request: Request<tonic::Streaming<PingRequest>>,
        ) -> GrpcResult<Self::PingChatStream> {
            let replies = request.into_inner().map(|item| match item {
                Ok(_) => Ok(PingReply {
                    message: "pong".to_string(),
                }),
                Err(status) => Err(status),
            });

            Ok(GrpcResponse::stream(replies))
        }
    }

    // ---- web controller -----------------------------------------------------

    #[controller(kind = Controller::Web, path = "/")]
    struct WebController;

    impl WebController {
        #[get("/ping")]
        async fn ping(&self) -> String {
            "pong".to_string()
        }

        #[post("/echo")]
        async fn echo(&self, req: sword::web::Request) -> WebResult {
            let items: Vec<String> = req.body()?;
            Ok(JsonResponse::Ok().data(items.len()).message("echo"))
        }
    }

    // ---- module -------------------------------------------------------------

    struct MixedModule;

    impl Module for MixedModule {
        fn register_controllers(controllers: &ControllerRegistry) {
            controllers.register::<PingController>();
            controllers.register::<WebController>();
        }
    }

    // ---- harness ------------------------------------------------------------

    struct TestApp {
        handle: Option<tokio::task::JoinHandle<()>>,
    }

    impl TestApp {
        async fn stop(mut self) {
            if let Some(handle) = self.handle.take() {
                handle.abort();
                let _ = handle.await;
            }
        }
    }

    impl Drop for TestApp {
        fn drop(&mut self) {
            if let Some(handle) = self.handle.take() {
                handle.abort();
            }
        }
    }

    async fn start_app() -> TestApp {
        let config_path = format!("{}/config/config.toml", env!("CARGO_MANIFEST_DIR"));

        let app = Application::from_config_path(&config_path)
            .expect("application builder")
            .with_module::<MixedModule>()
            .build()
            .expect("application");

        let handle = tokio::spawn(async move {
            let _ = app.run().await;
        });
        let app = TestApp {
            handle: Some(handle),
        };

        for _ in 0..100 {
            let web_ready = tokio::net::TcpStream::connect(WEB_ADDR).await.is_ok();
            let grpc_ready = tonic::transport::Channel::from_static(GRPC_ADDR)
                .connect()
                .await
                .is_ok();

            if web_ready && grpc_ready {
                return app;
            }

            tokio::time::sleep(Duration::from_millis(30)).await;
        }

        panic!("servers did not become ready");
    }

    struct HttpResponse {
        status: u16,
        head: String,
        body: String,
    }

    async fn http_request(
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &str,
    ) -> HttpResponse {
        let mut stream = tokio::net::TcpStream::connect(WEB_ADDR)
            .await
            .unwrap_or_else(|err| panic!("web server not reachable at {WEB_ADDR}: {err}"));

        let mut request =
            format!("{method} {path} HTTP/1.1\r\nHost: {WEB_ADDR}\r\nConnection: close\r\n");
        for (name, value) in headers {
            request.push_str(&format!("{name}: {value}\r\n"));
        }
        if !body.is_empty() {
            request.push_str(&format!("Content-Length: {}\r\n", body.len()));
        }
        request.push_str("\r\n");
        request.push_str(body);

        let _ = stream.write_all(request.as_bytes()).await;

        let mut response = Vec::new();
        stream
            .read_to_end(&mut response)
            .await
            .expect("read response");

        let text = String::from_utf8_lossy(&response).to_string();
        let (head, body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
        let status = head
            .lines()
            .next()
            .and_then(|line| line.split_whitespace().nth(1))
            .and_then(|code| code.parse::<u16>().ok())
            .unwrap_or(0);

        HttpResponse {
            status,
            head: head.to_string(),
            body: body.to_string(),
        }
    }

    async fn http_get(path: &str) -> HttpResponse {
        http_request("GET", path, &[], "").await
    }

    async fn grpc_client()
    -> proto::ping_service_client::PingServiceClient<tonic::transport::Channel> {
        proto::ping_service_client::PingServiceClient::connect(GRPC_ADDR)
            .await
            .expect("grpc client must connect")
    }

    #[tokio::test]
    #[serial]
    async fn web_and_grpc_run_together() {
        let app = start_app().await;

        let mut client = grpc_client().await;

        let reply = client
            .ping(Request::new(PingRequest {}))
            .await
            .expect("ping should succeed")
            .into_inner();

        assert_eq!(reply.message, "pong");

        let response = http_get("/ping").await;
        assert_eq!(response.status, 200);
        assert!(
            response.body.contains("pong"),
            "web response did not contain the expected body: {response:?}",
            response = response.body
        );

        app.stop().await;
    }

    #[tokio::test]
    #[serial]
    async fn web_route_responds_without_grpc_client() {
        let app = start_app().await;

        let response = http_get("/ping").await;

        assert_eq!(response.status, 200);
        assert!(response.body.contains("pong"));
        assert!(
            response.head.to_ascii_lowercase().contains("x-request-id"),
            "web response should carry a request id: {}",
            response.head
        );

        app.stop().await;
    }

    #[tokio::test]
    #[serial]
    async fn grpc_unary_responds_without_web_request() {
        let app = start_app().await;

        let mut client = grpc_client().await;
        let reply = client
            .ping(Request::new(PingRequest {}))
            .await
            .expect("ping should succeed")
            .into_inner();

        assert_eq!(reply.message, "pong");

        app.stop().await;
    }

    #[tokio::test]
    #[serial]
    async fn web_404_does_not_break_grpc() {
        let app = start_app().await;

        let response = http_get("/definitely-not-a-route").await;
        assert_eq!(response.status, 404);
        assert!(response.body.contains("\"code\":404"));
        assert!(response.head.to_ascii_lowercase().contains("x-request-id"));

        let mut client = grpc_client().await;
        let reply = client
            .ping(Request::new(PingRequest {}))
            .await
            .expect("grpc should still work after a web 404")
            .into_inner();
        assert_eq!(reply.message, "pong");

        app.stop().await;
    }

    #[tokio::test]
    #[serial]
    async fn grpc_invalid_argument_does_not_break_web() {
        let app = start_app().await;

        let mut client = grpc_client().await;
        let status = client
            .echo(Request::new(EchoRequest {
                message: String::new(),
            }))
            .await
            .expect_err("empty echo should fail");

        assert_eq!(status.code(), tonic::Code::InvalidArgument);
        assert!(status.message().contains("message must not be empty"));

        let response = http_get("/ping").await;
        assert_eq!(response.status, 200);

        app.stop().await;
    }

    #[tokio::test]
    #[serial]
    async fn grpc_server_streaming_delivers_every_message() {
        let app = start_app().await;

        let mut client = grpc_client().await;
        let web_task = tokio::spawn(async { http_get("/ping").await });

        let mut stream = client
            .ping_stream(Request::new(PingRequest {}))
            .await
            .expect("server stream should start")
            .into_inner();

        let mut messages = Vec::new();
        while let Some(reply) = stream.message().await.expect("stream item") {
            messages.push(reply.message);
        }

        assert_eq!(messages, vec!["pong-1", "pong-2", "pong-3"]);
        assert_eq!(web_task.await.expect("web task").status, 200);

        app.stop().await;
    }

    #[tokio::test]
    #[serial]
    async fn grpc_client_streaming_aggregates_all_messages() {
        let app = start_app().await;

        let mut client = grpc_client().await;
        let requests = tokio_stream::iter(vec![PingRequest {}; 5]);

        let reply = client
            .ping_collect(requests)
            .await
            .expect("client stream should succeed")
            .into_inner();
        assert_eq!(reply.message, "collected 5");

        assert_eq!(http_get("/ping").await.status, 200);

        app.stop().await;
    }

    #[tokio::test]
    #[serial]
    async fn grpc_bidirectional_stream_interleaves_with_web() {
        let app = start_app().await;

        let mut client = grpc_client().await;
        let requests = tokio_stream::iter(vec![PingRequest {}; 3]);

        let mut replies = client
            .ping_chat(requests)
            .await
            .expect("bidi stream should start")
            .into_inner();

        let web_tasks: Vec<_> = (0..3)
            .map(|_| tokio::spawn(async { http_get("/ping").await }))
            .collect();

        let mut messages = Vec::new();
        while let Some(reply) = replies.message().await.expect("bidi item") {
            messages.push(reply.message);
        }

        assert_eq!(messages, vec!["pong", "pong", "pong"]);
        for task in web_tasks {
            assert_eq!(task.await.expect("web task").status, 200);
        }

        app.stop().await;
    }

    #[tokio::test]
    #[serial]
    async fn concurrent_web_and_grpc_requests_all_succeed() {
        let app = start_app().await;
        let client = grpc_client().await;

        let mut tasks = Vec::new();
        for _ in 0..25 {
            tasks.push(tokio::spawn(async {
                let response = http_get("/ping").await;
                response.status == 200 && response.body.contains("pong")
            }));
        }
        for _ in 0..25 {
            let mut client = client.clone();
            tasks.push(tokio::spawn(async move {
                client
                    .ping(Request::new(PingRequest {}))
                    .await
                    .map(|reply| reply.into_inner().message == "pong")
                    .unwrap_or(false)
            }));
        }

        for task in tasks {
            assert!(
                task.await.expect("request task"),
                "a concurrent request failed"
            );
        }

        app.stop().await;
    }

    #[tokio::test]
    #[serial]
    async fn grpc_metadata_reaches_handler_and_web_keeps_request_id() {
        let app = start_app().await;

        let mut client = grpc_client().await;
        let mut request = Request::new(EchoRequest {
            message: "hello".to_string(),
        });
        request
            .metadata_mut()
            .insert("x-test-header", "metadata-value".parse().unwrap());

        let reply = client
            .echo(request)
            .await
            .expect("echo with metadata should succeed")
            .into_inner();
        assert_eq!(reply.message, "hello:metadata-value");

        let web = http_get("/ping").await;
        assert_eq!(web.status, 200);
        assert!(web.head.to_ascii_lowercase().contains("x-request-id"));

        app.stop().await;
    }

    #[tokio::test]
    #[serial]
    async fn web_and_grpc_enforce_their_body_limits_independently() {
        let app = start_app().await;
        let mut client = grpc_client().await;

        let small_web = http_request(
            "POST",
            "/echo",
            &[("Content-Type", "application/json")],
            "[\"a\",\"b\"]",
        )
        .await;
        assert_eq!(small_web.status, 200);
        assert!(small_web.body.contains("\"data\":2"));

        let small_grpc = client
            .echo(Request::new(EchoRequest {
                message: "ok".to_string(),
            }))
            .await
            .expect("small echo should succeed")
            .into_inner();
        assert_eq!(small_grpc.message, "ok");

        let oversized_web = "x".repeat(1_000_001);
        let web_response = http_request(
            "POST",
            "/echo",
            &[("Content-Type", "application/json")],
            &oversized_web,
        )
        .await;
        assert_eq!(web_response.status, 413);
        assert!(web_response.body.contains("413"));

        let oversized_grpc = client
            .echo(Request::new(EchoRequest {
                message: "x".repeat(2 * 1024 * 1024 + 1),
            }))
            .await;
        let status = oversized_grpc.expect_err("oversized grpc message should fail");
        assert_eq!(status.code(), tonic::Code::OutOfRange);

        assert_eq!(http_get("/ping").await.status, 200);
        let reply = client
            .ping(Request::new(PingRequest {}))
            .await
            .expect("grpc should still work after limits")
            .into_inner();
        assert_eq!(reply.message, "pong");

        app.stop().await;
    }
}
