mod shared;
mod users;

use sword::prelude::*;
use sword_plugins_example::sqlx_sqlite::SqlxSqlitePlugin;

use crate::{shared::SharedModule, users::UsersModule};

#[sword::main]
async fn main() -> Result<(), Error> {
    tracing::info!("Starting gRPC Greeter example...");

    let config = Config::builder()
        .add_file("config/config.toml")
        .build()
        .expect("Failed to load configuration");

    let app = Application::from_config(config)?
        .with_plugin::<SqlxSqlitePlugin>()
        .with_module::<SharedModule>()
        .with_module::<UsersModule>()
        .build()?;

    app.run().await?;

    Ok(())
}
