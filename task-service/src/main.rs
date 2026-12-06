mod auth;
mod errors;
mod handlers;
mod http;
mod models;
mod openapi;
mod repository;
mod service;

use sqlx::SqlitePool;

use crate::{auth::JwtConfig, http::AppState, repository::OrderRepo, service::OrderService};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let jwt_config = JwtConfig::from_env()?;
    let pool = SqlitePool::connect("sqlite://pizzeria.db?mode=rwc").await?;

    sqlx::migrate!().run(&pool).await?;

    let repo = OrderRepo::new(pool);
    let service = OrderService::new(repo);
    let app_state = AppState {
        order_service: service,
        jwt_config: jwt_config,
    };
    let app = http::router(app_state);

    let port = std::env::var("AUTH_PORT").unwrap_or_else(|_| "4000".to_string());
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}")).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
