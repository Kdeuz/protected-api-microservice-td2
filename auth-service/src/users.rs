use sqlx::SqlitePool;
use uuid::Uuid;

pub async fn init(db: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS users (
            id         TEXT PRIMARY KEY,
            google_sub TEXT NOT NULL UNIQUE,
            email      TEXT NOT NULL,
            role       TEXT NOT NULL DEFAULT 'user'
        )",
    )
    .execute(db)
    .await?;
    Ok(())
}

/// Finds ot creates the user, returns (internal id, role).
pub async fn upsert(
    db: &SqlitePool,
    google_sub: &str,
    email: &str,
) -> Result<(String, String), sqlx::Error> {
    sqlx::query_as::<_, (String, String)>(
        "INSERT INTO users (id, google_sub, email) VALUES (?, ?, ?)
         ON CONFLICT(google_sub) DO UPDATE SET email = excluded.email
         RETURNING id, role",
    )
    .bind(format!("u_{}", Uuid::new_v4().simple()))
    .bind(google_sub)
    .bind(email)
    .fetch_one(db)
    .await
}
