use utoipa::OpenApi;

use crate::handlers;
use crate::models::{CreateOrder, Order, OrderStatus, PatchOrder, ReplaceOrder};

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Pizzeria API",
        version = "0.1.0",
        description = "Create, follow and manage pizza orders."
    ),
    paths(
        handlers::list,
        handlers::get,
        handlers::create,
        handlers::replace,
        handlers::patch,
        handlers::delete,
    ),
    components(schemas(Order, OrderStatus, CreateOrder, ReplaceOrder, PatchOrder)),
    tags(
        (name = "orders", description = "Pizza orders")
    )
)]
pub struct ApiDoc;
