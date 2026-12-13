use actix_web::{http::StatusCode, HttpResponse, ResponseError};
use serde::Serialize;
use thiserror::Error;

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("请求参数无效: {0}")]
    BadRequest(String),

    #[error("未登录或认证令牌已失效: {0}")]
    Unauthorized(String),

    #[error("无权执行此操作: {0}")]
    Forbidden(String),

    #[error("资源不存在: {0}")]
    NotFound(String),

    #[error("资源冲突: {0}")]
    Conflict(String),

    #[error("参数校验失败: {0}")]
    Validation(String),

    #[error("数据库操作失败")]
    Database(#[source] sea_orm::DbErr),

    #[error("内部服务错误")]
    Internal(#[from] anyhow::Error),
}

impl From<sea_orm::DbErr> for AppError {
    fn from(err: sea_orm::DbErr) -> Self {
        match &err {
            sea_orm::DbErr::RecordNotFound(msg) => Self::NotFound(msg.clone()),
            sea_orm::DbErr::Query(sea_orm::RuntimeErr::SqlxError(sqlx_err))
            | sea_orm::DbErr::Exec(sea_orm::RuntimeErr::SqlxError(sqlx_err)) => {
                if let Some(db_err) = sqlx_err.as_database_error() {
                    if db_err.code().as_deref() == Some("23505") {
                        return Self::Conflict("记录已存在，违反唯一性约束".to_string());
                    }
                    if db_err.code().as_deref() == Some("23503") {
                        return Self::BadRequest("关联的目标记录不存在".to_string());
                    }
                }
                Self::Database(err)
            }
            _ => Self::Database(err),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ErrorBody {
    pub code: &'static str,
    pub message: String,
}

impl AppError {
    pub fn error_code(&self) -> &'static str {
        match self {
            Self::BadRequest(_) => "BAD_REQUEST",
            Self::Unauthorized(_) => "UNAUTHORIZED",
            Self::Forbidden(_) => "FORBIDDEN",
            Self::NotFound(_) => "NOT_FOUND",
            Self::Conflict(_) => "CONFLICT",
            Self::Validation(_) => "VALIDATION_ERROR",
            Self::Database(_) | Self::Internal(_) => "INTERNAL_ERROR",
        }
    }

    pub fn client_message(&self) -> String {
        match self {
            Self::BadRequest(m)
            | Self::Unauthorized(m)
            | Self::Forbidden(m)
            | Self::NotFound(m)
            | Self::Conflict(m)
            | Self::Validation(m) => m.clone(),
            Self::Database(_) | Self::Internal(_) => "服务器内部错误，请稍后重试".to_string(),
        }
    }
}

impl ResponseError for AppError {
    fn status_code(&self) -> StatusCode {
        match self {
            Self::BadRequest(_) => StatusCode::BAD_REQUEST,
            Self::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            Self::Forbidden(_) => StatusCode::FORBIDDEN,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::Validation(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::Database(_) | Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn error_response(&self) -> HttpResponse {
        match self {
            Self::Database(e) => tracing::error!(error = ?e, "Database error"),
            Self::Internal(e) => tracing::error!(error = ?e, "Internal anyhow error chain"),
            _ => tracing::warn!(error = %self, "Client error"),
        }

        HttpResponse::build(self.status_code()).json(ErrorBody {
            code: self.error_code(),
            message: self.client_message(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Context;

    #[test]
    fn maps_anyhow_error_without_leaking_internals() {
        let inner: anyhow::Result<()> = Err(anyhow::anyhow!("secret db password or path"))
            .context("failed loading sensitive resource");
        let app_err: AppError = inner.unwrap_err().into();
        assert_eq!(app_err.status_code(), StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(app_err.error_code(), "INTERNAL_ERROR");
        assert!(!app_err.client_message().contains("secret"));
    }

    #[test]
    fn maps_domain_errors_to_expected_http_codes() {
        assert_eq!(
            AppError::BadRequest("bad".into()).status_code(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            AppError::Unauthorized("unauth".into()).status_code(),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            AppError::Forbidden("deny".into()).status_code(),
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            AppError::NotFound("missing".into()).status_code(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            AppError::Conflict("dup".into()).status_code(),
            StatusCode::CONFLICT
        );
        assert_eq!(
            AppError::Validation("invalid".into()).status_code(),
            StatusCode::UNPROCESSABLE_ENTITY
        );
    }
}
