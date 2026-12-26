use std::time::Duration;

use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use guard_app::server::CommandError;
use guard_core::error_code::ErrorCode;
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, TS)]
#[ts(export_to = "ServerErrorCode.ts", rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum ServerErrorCode {
    Unauthorized,
    WrongServerPassword,
    HostNotAllowed,
    CrossSiteRequest,
    InvalidRequest,
    NotFound,
}

impl ServerErrorCode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unauthorized => "UNAUTHORIZED",
            Self::WrongServerPassword => "WRONG_SERVER_PASSWORD",
            Self::HostNotAllowed => "HOST_NOT_ALLOWED",
            Self::CrossSiteRequest => "CROSS_SITE_REQUEST",
            Self::InvalidRequest => "INVALID_REQUEST",
            Self::NotFound => "NOT_FOUND",
        }
    }

    const fn status(self) -> StatusCode {
        match self {
            Self::Unauthorized | Self::WrongServerPassword => StatusCode::UNAUTHORIZED,
            Self::HostNotAllowed | Self::CrossSiteRequest => StatusCode::FORBIDDEN,
            Self::InvalidRequest => StatusCode::BAD_REQUEST,
            Self::NotFound => StatusCode::NOT_FOUND,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Failure {
    status: StatusCode,
    code: &'static str,
    retry_after: Option<Duration>,
}

impl Failure {
    pub fn locked_out(retry_after: Duration) -> Self {
        Self {
            status: StatusCode::TOO_MANY_REQUESTS,
            code: ErrorCode::TooManyAttempts.as_str(),
            retry_after: Some(retry_after),
        }
    }
}

impl From<ServerErrorCode> for Failure {
    fn from(code: ServerErrorCode) -> Self {
        Self {
            status: code.status(),
            code: code.as_str(),
            retry_after: None,
        }
    }
}

// ! Never a 502 or 504, which a proxy may replace with a page of its own.
impl From<ErrorCode> for Failure {
    fn from(code: ErrorCode) -> Self {
        Self {
            status: StatusCode::UNPROCESSABLE_ENTITY,
            code: code.as_str(),
            retry_after: None,
        }
    }
}

impl From<CommandError> for Failure {
    fn from(error: CommandError) -> Self {
        match error {
            CommandError::UnknownCommand => ServerErrorCode::NotFound.into(),
            CommandError::InvalidArguments => ServerErrorCode::InvalidRequest.into(),
            CommandError::LockedOut { retry_after } => Self::locked_out(retry_after),
            CommandError::Failed(code) => code.into(),
        }
    }
}

#[derive(Serialize)]
struct ErrorBody {
    code: &'static str,
}

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        let mut response = (self.status, Json(ErrorBody { code: self.code })).into_response();

        if let Some(retry_after) = self.retry_after {
            let seconds = retry_after.as_millis().div_ceil(1000);

            response.headers_mut().insert(
                header::RETRY_AFTER,
                header::HeaderValue::from(seconds as u64),
            );
        }

        response
    }
}
