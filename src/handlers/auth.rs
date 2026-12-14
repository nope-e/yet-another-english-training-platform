use crate::auth::extractor::AuthUser;
use crate::dto::auth::{OidcAuthorizeQuery, OidcCallbackRequest};
use crate::dto::common::ApiResponse;
use crate::error::AppResult;
use crate::services::{auth_service, oidc_service};
use crate::state::AppState;
use actix_web::{web, HttpResponse};

async fn oidc_status(state: web::Data<AppState>) -> AppResult<HttpResponse> {
    let status = oidc_service::get_public_status(&state.db).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(status)))
}

async fn oidc_authorize(
    state: web::Data<AppState>,
    query: web::Query<OidcAuthorizeQuery>,
) -> AppResult<HttpResponse> {
    let res = oidc_service::start_authorize(&state, query.into_inner().redirect).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(res)))
}

async fn oidc_callback(
    state: web::Data<AppState>,
    body: web::Json<OidcCallbackRequest>,
) -> AppResult<HttpResponse> {
    let req = body.into_inner();
    let res = oidc_service::handle_callback(&state, req.code, req.state).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(res)))
}

async fn me(state: web::Data<AppState>, user: AuthUser) -> AppResult<HttpResponse> {
    let profile = auth_service::get_me(&state.db, user.user_id).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(profile)))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/auth")
            .route("/oidc/status", web::get().to(oidc_status))
            .route("/oidc/authorize", web::get().to(oidc_authorize))
            .route("/oidc/callback", web::post().to(oidc_callback))
            .route("/me", web::get().to(me)),
    );
}
