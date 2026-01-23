use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

/// API 錯誤類型
#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("資料庫連線錯誤: {0}")]
    DatabaseConnection(String),

    #[error("資料庫操作錯誤: {0}")]
    DatabaseOperation(String),

    #[error("無效的請求: {0}")]
    InvalidRequest(String),

    #[error("找不到資源: {0}")]
    NotFound(String),

    #[error("內部錯誤: {0}")]
    InternalError(String),

    #[error("內部錯誤: {0}")]
    Internal(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            ApiError::DatabaseConnection(msg) => (StatusCode::BAD_REQUEST, msg),
            ApiError::DatabaseOperation(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
            ApiError::InvalidRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            ApiError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            ApiError::InternalError(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
            ApiError::Internal(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
        };

        let body = Json(json!({
            "error": error_message,
        }));

        (status, body).into_response()
    }
}

impl From<anyhow::Error> for ApiError {
    fn from(err: anyhow::Error) -> Self {
        ApiError::Internal(err.to_string())
    }
}

pub type ApiResult<T> = Result<T, ApiError>;
