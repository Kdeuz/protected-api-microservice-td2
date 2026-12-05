use crate::{JwtConfig, handlers, openapi::ApiDoc, service::OrderService};
use axum::{Router, extract::FromRef, routing::get};
use utoipa::OpenApi;
use utoipa_scalar::{Scalar, Servable};

pub fn router(app_state: AppState) -> Router {
    Router::new()
        .route("/orders", get(handlers::list).post(handlers::create))
        .route(
            "/orders/{id}",
            get(handlers::get)
                .put(handlers::replace)
                .patch(handlers::patch)
                .delete(handlers::delete),
        )
        .with_state(app_state)
        .merge(Scalar::with_url("/scalar", ApiDoc::openapi()))
}

#[derive(Clone)]
pub struct AppState {
    pub order_service: OrderService,
    pub jwt_config: JwtConfig,
}

impl FromRef<AppState> for OrderService {
    fn from_ref(input: &AppState) -> Self {
        input.order_service.clone()
    }
}

impl FromRef<AppState> for JwtConfig {
    fn from_ref(input: &AppState) -> Self {
        input.jwt_config.clone()
    }
}
