use crate::{handlers, openapi::ApiDoc, service::OrderService};
use axum::{Router, routing::get};
use utoipa::OpenApi;
use utoipa_scalar::{Scalar, Servable};

pub fn router(service: OrderService) -> Router {
    Router::new()
        .route("/orders", get(handlers::list).post(handlers::create))
        .route(
            "/orders/{id}",
            get(handlers::get)
                .put(handlers::replace)
                .patch(handlers::patch)
                .delete(handlers::delete),
        )
        .with_state(service)
        .merge(Scalar::with_url("/scalar", ApiDoc::openapi()))
}
