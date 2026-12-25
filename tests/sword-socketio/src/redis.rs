#[cfg(test)]
mod startup {
    use axum_test::TestServer;
    use sword::prelude::*;
    use sword::socketio::*;

    #[controller(kind = Controller::SocketIo, namespace = "/redis")]
    struct RedisController;

    impl RedisController {
        #[on("connection")]
        async fn on_connect(&self, _: SocketContext) {}
    }

    struct RedisModule;

    impl Module for RedisModule {
        fn register_controllers(controllers: &ControllerRegistry) {
            controllers.register::<RedisController>();
        }
    }

    fn config_path(name: &str) -> String {
        format!("{}/config/redis/{name}", env!("CARGO_MANIFEST_DIR"))
    }

    #[test]
    fn missing_adapter_section_fails_config_validation() {
        let Err(err) = Application::from_config_path(config_path("missing-adapter.toml")) else {
            panic!("missing adapter section should fail validation");
        };

        assert!(err.diagnostic().reason().contains("adapter.redis"));
    }

    #[test]
    fn url_without_resp3_fails_config_validation() {
        let Err(err) = Application::from_config_path(config_path("invalid-url.toml")) else {
            panic!("URL without RESP3 should fail validation");
        };

        assert!(err.diagnostic().reason().contains("RESP3"));
    }

    #[test]
    fn invalid_redis_options_fail_config_validation() {
        let Err(err) = Application::from_config_path(config_path("invalid-options.toml")) else {
            panic!("invalid Redis options should fail validation");
        };
        let reason = err.diagnostic().reason();

        assert!(reason.contains("prefix"));
        assert!(reason.contains("request-timeout"));
        assert!(reason.contains("ack-response-buffer"));
        assert!(reason.contains("stream-buffer"));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn unreachable_redis_fails_during_build() {
        let builder = Application::from_config_path(config_path("unreachable.toml"))
            .expect("config should be valid");
        let Err(err) = builder.build() else {
            panic!("unreachable Redis should fail the build");
        };

        assert!(err.diagnostic().title().contains("Redis adapter"));
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn redis_adapter_builds_and_registers_namespace() {
        let app = Application::from_config_path(config_path("valid.toml"))
            .expect("config should be valid")
            .with_module::<RedisModule>()
            .build()
            .expect("Redis adapter should build");

        let server = TestServer::new(app.router());
        let response = server.get("/socket.io/?EIO=4&transport=polling").await;

        assert_eq!(response.status_code().as_u16(), 200);
    }
}
