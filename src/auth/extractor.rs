use crate::auth::jwt::verify_token;
use crate::entities::sea_orm_active_enums::UserRole;
use crate::error::AppError;
use crate::state::AppState;
use actix_web::{dev::Payload, http::header, web, FromRequest, HttpRequest};
use std::future::{ready, Ready};

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: i64,
    pub username: String,
    pub role: UserRole,
}

fn extract_bearer(req: &HttpRequest) -> Option<&str> {
    let auth_header = req.headers().get(header::AUTHORIZATION)?.to_str().ok()?;
    auth_header
        .strip_prefix("Bearer ")
        .or_else(|| auth_header.strip_prefix("bearer "))
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

impl FromRequest for AuthUser {
    type Error = AppError;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        let Some(state) = req.app_data::<web::Data<AppState>>() else {
            return ready(Err(AppError::Internal(anyhow::anyhow!(
                "AppState missing from request extensions"
            ))));
        };

        let Some(token) = extract_bearer(req) else {
            return ready(Err(AppError::Unauthorized("缺少 Bearer Token".to_string())));
        };

        match verify_token(token, &state.config.jwt_secret) {
            Ok(claims) => ready(Ok(AuthUser {
                user_id: claims.sub,
                username: claims.username,
                role: claims.role,
            })),
            Err(_) => ready(Err(AppError::Unauthorized("令牌无效或已过期".to_string()))),
        }
    }
}

#[derive(Debug, Clone)]
pub struct OptionalAuthUser(pub Option<AuthUser>);

impl FromRequest for OptionalAuthUser {
    type Error = AppError;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        let Some(state) = req.app_data::<web::Data<AppState>>() else {
            return ready(Ok(OptionalAuthUser(None)));
        };

        let Some(token) = extract_bearer(req) else {
            return ready(Ok(OptionalAuthUser(None)));
        };

        match verify_token(token, &state.config.jwt_secret) {
            Ok(claims) => ready(Ok(OptionalAuthUser(Some(AuthUser {
                user_id: claims.sub,
                username: claims.username,
                role: claims.role,
            })))),
            Err(_) => ready(Ok(OptionalAuthUser(None))),
        }
    }
}
