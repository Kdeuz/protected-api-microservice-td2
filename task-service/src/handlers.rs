use axum::Json;
use axum::extract::{Path, State};
use axum::http::{StatusCode, header};
use uuid::Uuid;

use crate::auth::CurrentUser;
use crate::{
    errors::ApiError,
    models::{CreateOrder, Order, PatchOrder, ReplaceOrder},
    service::OrderService,
};

/// List the caller's orders (all of them for an admin)
#[utoipa::path(
    get,
    path = "/orders",
    responses(
        (status = 200, description = "Visible orders, newest first", body = [Order]),
    ),
    tag = "orders"
)]
pub async fn list(
    State(service): State<OrderService>,
    user: CurrentUser,
) -> Result<Json<Vec<Order>>, ApiError> {
    let orders = service.list(&user).await?;
    Ok(Json(orders))
}

/// Get one order
#[utoipa::path(
    get,
    path = "/orders/{id}",
    params(("id" = Uuid, Path, description = "Order id")),
    responses(
        (status = 200, description = "The order", body = Order),
        (status = 404, description = "Order not found"),
    ),
    tag = "orders"
)]
pub async fn get(
    State(service): State<OrderService>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> Result<Json<Order>, ApiError> {
    let order = service.get(id, &user).await?;
    Ok(Json(order))
}

/// Create an order
#[utoipa::path(
    post,
    path = "/orders",
    request_body = CreateOrder,
    responses(
        (status = 201, description = "Order created", body = Order,
            headers(("location" = String, description = "URL of the new order"))),
        (status = 422, description = "Empty pizza or qty outside 1..=20"),
    ),
    tag = "orders"
)]
pub async fn create(
    State(service): State<OrderService>,
    user: CurrentUser,
    Json(input): Json<CreateOrder>,
) -> Result<(StatusCode, [(header::HeaderName, String); 1], Json<Order>), ApiError> {
    let order = service.create(input, &user).await?;
    let location = format!("/orders/{}", order.id);
    Ok((
        StatusCode::CREATED,
        [(header::LOCATION, location)],
        Json(order),
    ))
}

/// Replace an order
#[utoipa::path(
    put,
    path = "/orders/{id}",
    params(("id" = Uuid, Path, description = "Order id")),
    request_body = ReplaceOrder,
    responses(
        (status = 200, description = "Order replaced", body = Order),
        (status = 403, description = "Only an admin may change the status"),
        (status = 404, description = "Order not found"),
        (status = 422, description = "Empty pizza or qty outside 1..=20"),
    ),
    tag = "orders"
)]
pub async fn replace(
    State(service): State<OrderService>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<ReplaceOrder>,
) -> Result<Json<Order>, ApiError> {
    let order = service.replace(id, input, &user).await?;
    Ok(Json(order))
}

/// Update part of an order
#[utoipa::path(
    patch,
    path = "/orders/{id}",
    params(("id" = Uuid, Path, description = "Order id")),
    request_body = PatchOrder,
    responses(
        (status = 200, description = "Order updated", body = Order),
        (status = 403, description = "Only an admin may change the status"),
        (status = 404, description = "Order not found"),
        (status = 422, description = "Empty pizza or qty outside 1..=20"),
    ),
    tag = "orders"
)]
pub async fn patch(
    State(service): State<OrderService>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<PatchOrder>,
) -> Result<Json<Order>, ApiError> {
    let order = service.patch(id, input, &user).await?;
    Ok(Json(order))
}

/// Delete an order
#[utoipa::path(
    delete,
    path = "/orders/{id}",
    params(("id" = Uuid, Path, description = "Order id")),
    responses(
        (status = 204, description = "Order deleted"),
        (status = 404, description = "Order not found"),
    ),
    tag = "orders"
)]
pub async fn delete(
    State(service): State<OrderService>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    service.delete(id, &user).await?;
    Ok(StatusCode::NO_CONTENT)
}
