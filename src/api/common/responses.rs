use axum::{http::StatusCode, response::IntoResponse, Json};
use serde_json::json;

pub fn empty_response(status: StatusCode) -> impl IntoResponse {
    (status, Json(json!({})))
}

pub fn error_response(status: StatusCode, message: &str) -> impl IntoResponse {
    (
        status,
        Json(json!({
            "detail": message
        })),
    )
}
