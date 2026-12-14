use crate::auth::jwt::verify_token;
use crate::entities::sea_orm_active_enums::UserRole;
use crate::entities::users;
use crate::error::AppError;
use crate::services::admin_service;
use crate::state::AppState;
use actix_web::{dev::Payload, http::header, web, FromRequest, HttpRequest};
use sea_orm::EntityTrait;
use std::future::{ready, Future, Ready};
use std::pin::Pin;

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
            Ok(claims) if claims.sub > 0 => ready(Ok(AuthUser {
                user_id: claims.sub,
                username: claims.username,
                role: claims.role,
            })),
            Ok(_) => ready(Err(AppError::Unauthorized(
                "请使用普通用户 OIDC 账号登录".to_string(),
            ))),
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
            Ok(claims) if claims.sub > 0 => ready(Ok(OptionalAuthUser(Some(AuthUser {
                user_id: claims.sub,
                username: claims.username,
                role: claims.role,
            })))),
            _ => ready(Ok(OptionalAuthUser(None))),
        }
    }
}

/// Extractor for Admin Console routes.
/// Accepts either:
/// - An OIDC user with `role == UserRole::Admin` (re-verified against DB), OR
/// - The bootstrap admin session (`sub == 0` with `role == UserRole::Admin`, issued via `ADMIN_PASSWORD`).
#[derive(Debug, Clone)]
pub struct AdminUser {
    pub user_id: i64,
    pub username: String,
    pub is_bootstrap_admin: bool,
}

impl FromRequest for AdminUser {
    type Error = AppError;
    type Future = Pin<Box<dyn Future<Output = Result<Self, Self::Error>>>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        let state = req.app_data::<web::Data<AppState>>().cloned();
        let token = extract_bearer(req).map(str::to_string);

        Box::pin(async move {
            let state = state.ok_or_else(|| {
                AppError::Internal(anyhow::anyhow!("AppState missing from request extensions"))
            })?;

            let token = token
                .ok_or_else(|| AppError::Unauthorized("缺少管理员认证令牌".to_string()))?;

            let claims = verify_token(&token, &state.config.jwt_secret)
                .map_err(|_| AppError::Unauthorized("管理员令牌无效或已过期".to_string()))?;

            if claims.role != UserRole::Admin {
                return Err(AppError::Forbidden("需要管理员权限".to_string()));
            }

            // Bootstrap admin (sub == 0)
            if claims.sub == 0 {
                if state.config.admin_password.is_none() {
                    return Err(AppError::Unauthorized("管理员密码登录未启用".to_string()));
                }
                if admin_service::is_password_login_locked_by_admin(&state.db).await? {
                    return Err(AppError::Unauthorized(
                        "系统已存在管理员账号，管理员密码登录会话已失效，请使用 OIDC 管理员账号登录"
                            .to_string(),
                    ));
                }
                return Ok(AdminUser {
                    user_id: 0,
                    username: claims.username,
                    is_bootstrap_admin: true,
                });
            }

            // OIDC user: verify still exists and still has Admin role in DB
            let user = users::Entity::find_by_id(claims.sub)
                .one(&state.db)
                .await?
                .ok_or_else(|| AppError::Unauthorized("用户不存在或已被删除".to_string()))?;

            if user.role != UserRole::Admin {
                return Err(AppError::Forbidden("当前账号已不再拥有管理员权限".to_string()));
            }

            Ok(AdminUser {
                user_id: user.id,
                username: user.username,
                is_bootstrap_admin: false,
            })
        })
    }
}
