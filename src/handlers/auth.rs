use crate::auth::extractor::AuthUser;
use crate::dto::auth::{LoginRequest, RegisterRequest};
use crate::dto::common::ApiResponse;
use crate::error::AppResult;
use crate::services::auth_service;
use crate::state::AppState;
use actix_web::{web, HttpResponse};

async fn register(
    state: web::Data<AppState>,
    body: web::Json<RegisterRequest>,
) -> AppResult<HttpResponse> {
    let res = auth_service::register(&state.db, &state.config, body.into_inner()).await?;
    Ok(HttpResponse::Created().json(ApiResponse::ok(res)))
}

async fn login(
    state: web::Data<AppState>,
    body: web::Json<LoginRequest>,
) -> AppResult<HttpResponse> {
    let res = auth_service::login(&state.db, &state.config, body.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(res)))
}

async fn me(state: web::Data<AppState>, user: AuthUser) -> AppResult<HttpResponse> {
    let profile = auth_service::get_me(&state.db, user.user_id).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(profile)))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/auth")
            .route("/register", web::post().to(register))
            .route("/login", web::post().to(login))
            .route("/me", web::get().to(me)),
    );
}
