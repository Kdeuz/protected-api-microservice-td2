mod google;
mod handlers;
mod token;
mod users;

use axum::{Router, routing::get};
use sqlx::SqlitePool;

use crate::{google::GoogleConfig, token::JwtIssuer};

#[derive(Clone)]
pub struct AppState {
    pub issuer: JwtIssuer,
    pub google: GoogleConfig,
    pub http: reqwest::Client,
    pub db: SqlitePool,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let db = SqlitePool::connect("sqlite://auth.db?mode=rwc").await?;
    users::init(&db).await?;

    let state = AppState {
        issuer: JwtIssuer::from_env()?,
        google: GoogleConfig::from_env()?,
        http: reqwest::Client::new(),
        db,
    };

    let app = Router::new()
        .route("/login", get(handlers::login))
        .route("/callback", get(handlers::callback))
        .with_state(state);

    let port = std::env::var("AUTH_PORT").unwrap_or_else(|_| "4000".to_string());
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}")).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
