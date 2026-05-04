use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use std::fmt;
use uuid::Uuid;
use vel_api_types::ApiResponse;

#[derive(Debug)]
pub struct AppError {
    status: StatusCode,
    code: &'static str,
    message: String,
}

impl AppError {
    pub fn unauthorized(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::UNAUTHORIZED,
            code: "unauthorized",
            message: message.into(),
        }
    }

    pub fn bad_request(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            code: "validation_error",
            message: message.into(),
        }
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            code: "internal_error",
            message: message.into(),
        }
    }

    pub fn data_corrupted(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            code: "data_corrupted",
            message: message.into(),
        }
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::FORBIDDEN,
            code: "forbidden",
            message: message.into(),
        }
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::CONFLICT,
            code: "conflict",
            message: message.into(),
        }
    }

    pub fn too_many_requests(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::TOO_MANY_REQUESTS,
            code: "rate_limited",
            message: message.into(),
        }
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::NOT_FOUND,
            code: "not_found",
            message: message.into(),
        }
    }

    pub fn not_implemented(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::NOT_IMPLEMENTED,
            code: "not_implemented",
            message: message.into(),
        }
    }

    pub fn gone(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::GONE,
            code: "deprecated",
            message: message.into(),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let request_id = format!("req_{}", Uuid::new_v4().simple());
        let body = Json(ApiResponse::<serde_json::Value>::error(
            self.code,
            self.message,
            request_id,
        ));

        (self.status, body).into_response()
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl From<vel_storage::StorageError> for AppError {
    fn from(error: vel_storage::StorageError) -> Self {
        match error {
            vel_storage::StorageError::Validation(message) => Self::bad_request(message),
            vel_storage::StorageError::NotFound(message) => Self::not_found(message),
            vel_storage::StorageError::DataCorrupted(message) => Self::data_corrupted(message),
            vel_storage::StorageError::InvalidTimestamp(message) => {
                Self::data_corrupted(format!("invalid persisted timestamp: {message}"))
            }
            vel_storage::StorageError::Database(error) => Self::internal(error.to_string()),
            vel_storage::StorageError::Migration(error) => Self::internal(error.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vel_storage::StorageError;

    #[test]
    fn storage_error_validation_maps_to_bad_request() {
        let error = AppError::from(StorageError::Validation("bad input".to_string()));

        assert_eq!(error.status, StatusCode::BAD_REQUEST);
        assert_eq!(error.code, "validation_error");
        assert_eq!(error.message, "bad input");
    }

    #[test]
    fn storage_error_not_found_maps_to_not_found() {
        let error = AppError::from(StorageError::NotFound("missing row".to_string()));

        assert_eq!(error.status, StatusCode::NOT_FOUND);
        assert_eq!(error.code, "not_found");
        assert_eq!(error.message, "missing row");
    }

    #[test]
    fn storage_error_data_corrupted_maps_to_corruption_class() {
        let error = AppError::from(StorageError::DataCorrupted("invalid json".to_string()));

        assert_eq!(error.status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(error.code, "data_corrupted");
        assert_eq!(error.message, "invalid json");
    }

    #[test]
    fn storage_error_invalid_timestamp_maps_to_corruption_class() {
        let error = AppError::from(StorageError::InvalidTimestamp("out of range".to_string()));

        assert_eq!(error.status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(error.code, "data_corrupted");
        assert_eq!(error.message, "invalid persisted timestamp: out of range");
    }

    #[test]
    fn storage_error_database_maps_to_internal() {
        let error = AppError::from(StorageError::Database(sqlx::Error::RowNotFound));

        assert_eq!(error.status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(error.code, "internal_error");
        assert_eq!(
            error.message,
            "no rows returned by a query that expected to return at least one row"
        );
    }
}
