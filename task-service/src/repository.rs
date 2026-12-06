use sqlx::SqlitePool;
use uuid::Uuid;

use crate::models::Order;

#[derive(Clone)]
pub struct OrderRepo {
    pool: SqlitePool,
}

impl OrderRepo {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    /// `None` means every order (admin).
    pub async fn all(&self, owner: Option<&str>) -> Result<Vec<Order>, sqlx::Error> {
        sqlx::query_as::<_, Order>(
            "SELECT * FROM orders WHERE (?1 IS NULL OR owner = ?1) ORDER BY created_at DESC",
        )
        .bind(owner)
        .fetch_all(&self.pool)
        .await
    }

    pub async fn find(&self, id: Uuid) -> Result<Option<Order>, sqlx::Error> {
        sqlx::query_as::<_, Order>("SELECT * FROM orders WHERE id = ?")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
    }

    pub async fn save(&self, o: &Order) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT OR REPLACE INTO orders
                (id, pizza, qty, status, created_at, owner)
                VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(o.id)
        .bind(&o.pizza)
        .bind(o.qty)
        .bind(o.status)
        .bind(o.created_at)
        .bind(&o.owner)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn delete(&self, id: Uuid) -> Result<bool, sqlx::Error> {
        let r = sqlx::query("DELETE FROM orders WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(r.rows_affected() > 0)
    }
}
