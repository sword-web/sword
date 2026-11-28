use std::sync::Arc;

use uuid::Uuid;

use sword::prelude::*;
use sword_plugins_example::sqlx_sqlite::SqliteDatabase;

use super::entity::User;
use crate::shared::errors::AppResult;

#[injectable]
pub struct UserRepository {
    db: Arc<SqliteDatabase>,
}

impl UserRepository {
    pub async fn find_by_id(&self, id: &Uuid) -> AppResult<Option<User>> {
        let result = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = ?")
            .bind(id)
            .fetch_optional(self.db.pool())
            .await?;

        Ok(result)
    }

    pub async fn find_by_username(&self, username: &str) -> AppResult<Option<User>> {
        let result = sqlx::query_as::<_, User>("SELECT * FROM users WHERE username = ?")
            .bind(username)
            .fetch_optional(self.db.pool())
            .await?;

        Ok(result)
    }

    pub async fn find_all(&self) -> AppResult<Vec<User>> {
        let result = sqlx::query_as::<_, User>("SELECT * FROM users")
            .fetch_all(self.db.pool())
            .await?;

        Ok(result)
    }

    pub async fn save(&self, user: &User) -> AppResult<()> {
        sqlx::query(
            r#"
            INSERT INTO users (id, username, password)
            VALUES (?, ?, ?)
            ON CONFLICT (id)
            DO UPDATE SET
                username = EXCLUDED.username,
                password = EXCLUDED.password
        "#,
        )
        .bind(user.id)
        .bind(&user.username)
        .bind(&user.password)
        .execute(self.db.pool())
        .await?;

        Ok(())
    }

    pub async fn delete(&self, id: &Uuid) -> AppResult<()> {
        sqlx::query("DELETE FROM users WHERE id = ?")
            .bind(id)
            .execute(self.db.pool())
            .await?;

        Ok(())
    }
}
