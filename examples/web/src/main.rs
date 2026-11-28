pub mod mailer;
pub mod shared;
pub mod sse;
pub mod users;

use sword::prelude::*;
use sword_plugins_example::redis::RedisPlugin;
use sword_plugins_example::sqlx_sqlite::SqlxSqlitePlugin;

use crate::{mailer::MailerModule, shared::SharedModule, sse::SseModule, users::UsersModule};

#[sword::main]
async fn main() -> Result<(), Error> {
    tracing::info!("Starting Users Management example...");

    let app = Application::builder()?
        .with_plugin::<SqlxSqlitePlugin>()
        .with_plugin::<RedisPlugin>()
        .with_module::<SharedModule>()
        .with_module::<UsersModule>()
        .with_module::<MailerModule>()
        .with_module::<SseModule>()
        .build()?;

    app.run().await?;

    Ok(())
}
