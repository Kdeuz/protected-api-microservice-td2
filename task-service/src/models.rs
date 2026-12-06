use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Where an order is in its lifecycle. Stored as lowercase text in the DB
/// and serialized the same way in JSON ("pending", "baking", ...).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, sqlx::Type, utoipa::ToSchema)]
#[serde(rename_all = "lowercase")]
#[sqlx(type_name = "TEXT", rename_all = "lowercase")]
pub enum OrderStatus {
    Pending,
    Baking,
    Ready,
    Delivered,
}

#[derive(Clone, Serialize, sqlx::FromRow, utoipa::ToSchema)]
pub struct Order {
    pub id: Uuid,
    pub pizza: String,
    pub qty: u32,
    pub status: OrderStatus,
    pub created_at: DateTime<Utc>,
    pub owner: String,
}

/// Body for POST /orders, e.g. {"pizza": "margherita", "qty": 2}
#[derive(Deserialize, utoipa::ToSchema)]
pub struct CreateOrder {
    pub pizza: String,
    pub qty: u32,
}

/// Body for PUT /orders/{id}. Replaces the whole order.
#[derive(Deserialize, utoipa::ToSchema)]
pub struct ReplaceOrder {
    pub pizza: String,
    pub qty: u32,
    pub status: OrderStatus,
}

/// Body for PATCH /orders/{id}. Only the fields that are sent get updated.
#[derive(Deserialize, utoipa::ToSchema)]
pub struct PatchOrder {
    pub pizza: Option<String>,
    pub qty: Option<u32>,
    pub status: Option<OrderStatus>,
}
