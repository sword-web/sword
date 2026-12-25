use axum_test::TestServer;

use sword::prelude::*;

use crate::TestModule;

fn app_from_toml(toml: &str) -> Result<TestServer, String> {
    let config = Config::builder()
        .add_toml_str(toml)
        .build()
        .map_err(|error| error.to_string())?;

    let app = Application::from_config(config)
        .map_err(|error| error.to_string())?
        .with_module::<TestModule>()
        .build()
        .map_err(|error| error.to_string())?;

    Ok(TestServer::new(app.router()))
}

#[tokio::test]
async fn custom_req_path_serves_handshake_and_default_path_is_not_mounted() {
    let server = app_from_toml("[socketio]\nreq-path = \"/custom-socket\"\n")
        .expect("application with custom socket.io path should build");

    let custom = server.get("/custom-socket/?EIO=4&transport=polling").await;
    assert_eq!(
        custom.status_code().as_u16(),
        200,
        "custom socket.io path should serve the handshake"
    );
    assert!(
        custom.text().starts_with("0{"),
        "custom path should return the socket.io open packet"
    );

    let default = server.get("/socket.io/?EIO=4&transport=polling").await;
    assert_eq!(
        default.status_code().as_u16(),
        404,
        "the default socket.io path should not be mounted when req-path changes"
    );
}

#[test]
fn invalid_socketio_config_is_rejected_before_start() {
    let invalid_configs = [
        ("max-buffer-size = 0", "[socketio]\nmax-buffer-size = 0\n"),
        (
            "ws-read-buffer-size = 0",
            "[socketio]\nws-read-buffer-size = 0\n",
        ),
        ("unknown parser", "[socketio]\nparser = \"invalid\"\n"),
    ];

    for (label, toml) in invalid_configs {
        let result = app_from_toml(toml);
        assert!(
            result.is_err(),
            "configuration should be rejected for {label}"
        );
    }
}
