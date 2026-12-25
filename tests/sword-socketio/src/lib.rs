#[cfg(test)]
mod config;

#[cfg(test)]
mod cors;

#[cfg(test)]
mod not_found;

#[cfg(test)]
mod protocol;

#[cfg(test)]
use axum_test::TestServer;
#[cfg(test)]
use sword::prelude::*;
#[cfg(test)]
use sword::socketio::*;
#[cfg(test)]
use sword::web::CorsConfig;

#[cfg(test)]
pub(crate) fn cors_layer() -> tower_http::cors::CorsLayer {
    CorsConfig {
        allow_origins: Some(vec!["http://localhost:3000".to_string()]),
        allow_methods: Some(vec!["GET".to_string(), "POST".to_string()]),
        allow_headers: Some(vec![
            "Content-Type".to_string(),
            "Authorization".to_string(),
        ]),
        allow_credentials: Some(true),
        max_age: None,
        display: false,
    }
    .into()
}

#[cfg(test)]
#[controller(kind = Controller::SocketIo, namespace = "/socket")]
pub(crate) struct TestSocketIoController;

#[cfg(test)]
impl TestSocketIoController {
    #[on("connection")]
    async fn on_connect(&self, _: SocketContext) {
        println!("Client connected via test");
    }

    #[on("test")]
    async fn on_test(&self, socket: SocketContext) {
        socket.ack("response").ok();
    }
}

#[cfg(test)]
pub(crate) struct TestModule;

#[cfg(test)]
impl Module for TestModule {
    fn register_controllers(controllers: &ControllerRegistry) {
        controllers.register::<TestSocketIoController>();
    }
}

#[cfg(test)]
pub(crate) fn test_server() -> TestServer {
    let app = Application::builder()
        .expect("application builder")
        .with_module::<TestModule>()
        .build()
        .expect("application")
        .with_router(|router| router.layer(cors_layer()));

    TestServer::new(app.router())
}
