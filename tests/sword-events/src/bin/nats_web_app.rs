use sword_events_tests::build_app;

#[tokio::main]
async fn main() {
    let config = std::env::var("APP_CONFIG").expect("APP_CONFIG is required");
    let app = build_app(&config);

    app.run().await.expect("application run failed");
}
