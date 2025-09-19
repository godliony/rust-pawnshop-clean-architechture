use axum::{http::StatusCode, response::{IntoResponse, Response}, Json};
use serde_json::json;
pub struct ErrorResponse{
    pub error: String,
    pub status_code: StatusCode,
}
// IntoResponse คือข้อบังคับการส่ง Response กลับของ axum
impl IntoResponse for ErrorResponse {
    fn into_response(self) -> Response {
        (
            self.status_code,
            Json(json!(
                {
                    "error": self.error
                }
            ))
        ).into_response()
    }
}

pub trait IntoErrorResponse {
    fn error (&self) -> ErrorResponse;
}

pub enum APIError {
    CustomerAlreadyExists(String),
    CustomerAddingError(sqlx::Error),
    CustomerNotFound(i32),
}

impl IntoErrorResponse for APIError {
    fn error (&self) -> ErrorResponse {
        match self {
            Self::CustomerAlreadyExists(name) => ErrorResponse { 
                error: format!("Customer is already exists: {}", name), 
                status_code: StatusCode::BAD_REQUEST, 
            },
            Self::CustomerAddingError(err) => ErrorResponse { 
                error: format!("Failed to add customer {:?}", err), 
                status_code: StatusCode::INTERNAL_SERVER_ERROR, 
            },
            Self::CustomerNotFound(id) => ErrorResponse { 
                error: format!("Customer not found {}", id), 
                status_code: StatusCode::NOT_FOUND, 
            },
        }
    }
}