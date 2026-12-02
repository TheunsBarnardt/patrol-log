use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ApiErrorBody {
    pub error: String,
    pub message: String,
    #[serde(default)]
    pub details: Option<serde_json::Value>,
}

#[derive(Debug, Clone)]
pub struct ApiError {
    pub status: u16,
    pub body: ApiErrorBody,
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.body.message)
    }
}

impl std::error::Error for ApiError {}

/// True only for real session failures (never HTML/502 as logout).
pub fn is_session_auth_failure(status: u16, code: Option<&str>) -> bool {
    match (status, code) {
        (401, Some("LOGIN_INVALID_CREDENTIALS")) => true,
        (403, Some("LOGIN_DEVICE_REVOKED")) => true,
        (403, Some("LOGIN_ACCOUNT_INACTIVE")) => true,
        _ => false,
    }
}
