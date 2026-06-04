use actix_web::HttpResponse;
use serde_json::json;

use crate::adapters::AdapterError;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("not found")]
    NotFound,
    #[error("{0}")]
    Unauthorized(String),
    #[error("{0}")]
    Forbidden(String),
    #[error("{0}")]
    Unprocessable(String),
    #[error("database: {0}")]
    Db(#[from] sqlx::Error),
    #[error("payment: {0}")]
    Payment(#[from] AdapterError),
}

impl actix_web::ResponseError for AppError {
    fn error_response(&self) -> HttpResponse {
        match self {
            AppError::NotFound => {
                HttpResponse::NotFound().json(json!({ "error": "not found" }))
            }
            AppError::Unauthorized(msg) => {
                HttpResponse::Unauthorized().json(json!({ "error": msg }))
            }
            AppError::Forbidden(msg) => {
                HttpResponse::Forbidden().json(json!({ "error": msg }))
            }
            AppError::Unprocessable(msg) => {
                HttpResponse::UnprocessableEntity().json(json!({ "error": msg }))
            }
            AppError::Db(e) => {
                tracing::error!("db: {e}");
                HttpResponse::InternalServerError()
                    .json(json!({ "error": "internal server error" }))
            }
            AppError::Payment(AdapterError::Rejected(msg)) => {
                HttpResponse::UnprocessableEntity().json(json!({ "error": msg }))
            }
            AppError::Payment(e) => {
                tracing::error!("payment adapter: {e}");
                HttpResponse::BadGateway().json(json!({ "error": "payment provider unavailable" }))
            }
        }
    }
}
