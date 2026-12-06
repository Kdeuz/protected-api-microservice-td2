use crate::service::ServiceError;
use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

pub struct ApiError(pub ServiceError);

impl From<ServiceError> for ApiError {
    fn from(e: ServiceError) -> Self {
        ApiError(e)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self.0 {
            ServiceError::NotFound => (StatusCode::NOT_FOUND, "order not found"),
            ServiceError::EmptyPizza => (StatusCode::UNPROCESSABLE_ENTITY, "pizza is empty"),
            ServiceError::InvalidQuantity => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "qty must be between 1 and 20",
            ),
            ServiceError::Db(e) => {
                eprintln!("database error: {e}");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal error")
            }
            ServiceError::Forbidden => (StatusCode::FORBIDDEN, "forbidden"),
        };
        (status, message).into_response()
    }
}
