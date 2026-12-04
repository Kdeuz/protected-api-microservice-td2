mod auth;
mod errors;
mod handlers;
mod http;
mod models;
mod openapi;
mod repository;
mod service;

use sqlx::SqlitePool;

use crate::{repository::OrderRepo, service::OrderService};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let pool = SqlitePool::connect("sqlite://pizzeria.db?mode=rwc").await?;

    sqlx::migrate!().run(&pool).await?;

    let repo = OrderRepo::new(pool);
    let service = OrderService::new(repo);
    let app = http::router(service);

    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}")).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
