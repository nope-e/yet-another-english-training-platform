use crate::auth::extractor::AdminUser;
use crate::dto::admin::{
    AdminLoginRequest, AdminMeResponse, AdminUserListQuery, TestOidcDiscoveryRequest,
    UpdateOidcConfigRequest, UpdateUserRoleRequest,
};
use crate::dto::common::ApiResponse;
use crate::error::AppResult;
use crate::services::{admin_service, auth_service, oidc_service};
use crate::state::AppState;
use actix_web::{web, HttpResponse};

async fn auth_status(state: web::Data<AppState>) -> AppResult<HttpResponse> {
    let res = admin_service::get_admin_auth_status(&state.db, &state.config).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(res)))
}

async fn admin_login(
    state: web::Data<AppState>,
    body: web::Json<AdminLoginRequest>,
) -> AppResult<HttpResponse> {
    let res =
        admin_service::admin_password_login(&state.db, &state.config, body.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(res)))
}

async fn admin_me(admin: AdminUser) -> AppResult<HttpResponse> {
    Ok(HttpResponse::Ok().json(ApiResponse::ok(AdminMeResponse {
        is_admin: true,
        user_id: admin.user_id,
        username: admin.username,
        is_bootstrap_admin: admin.is_bootstrap_admin,
    })))
}

async fn get_oidc_config(
    state: web::Data<AppState>,
    _admin: AdminUser,
) -> AppResult<HttpResponse> {
    let cfg = admin_service::get_oidc_config(&state.db).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(cfg)))
}

async fn update_oidc_config(
    state: web::Data<AppState>,
    _admin: AdminUser,
    body: web::Json<UpdateOidcConfigRequest>,
) -> AppResult<HttpResponse> {
    let cfg = admin_service::update_oidc_config(&state.db, body.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(cfg)))
}

async fn test_oidc_discovery(
    state: web::Data<AppState>,
    _admin: AdminUser,
    body: web::Json<TestOidcDiscoveryRequest>,
) -> AppResult<HttpResponse> {
    let res = oidc_service::test_discovery(&state.http_client, &body.issuer_url).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(res)))
}

async fn list_users(
    state: web::Data<AppState>,
    _admin: AdminUser,
    query: web::Query<AdminUserListQuery>,
) -> AppResult<HttpResponse> {
    let data = admin_service::list_users(&state.db, query.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(data)))
}

async fn get_user_detail(
    state: web::Data<AppState>,
    _admin: AdminUser,
    path: web::Path<i64>,
) -> AppResult<HttpResponse> {
    let detail = admin_service::get_user_detail(&state.db, path.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(detail)))
}

async fn update_user_role(
    state: web::Data<AppState>,
    admin: AdminUser,
    path: web::Path<i64>,
    body: web::Json<UpdateUserRoleRequest>,
) -> AppResult<HttpResponse> {
    let updated =
        admin_service::update_user_role(&state.db, &admin, path.into_inner(), body.into_inner())
            .await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(auth_service::to_profile(updated))))
}

async fn clear_user_data(
    state: web::Data<AppState>,
    _admin: AdminUser,
    path: web::Path<i64>,
) -> AppResult<HttpResponse> {
    let res = admin_service::clear_user_data(&state.db, path.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(res)))
}

async fn delete_user(
    state: web::Data<AppState>,
    admin: AdminUser,
    path: web::Path<i64>,
) -> AppResult<HttpResponse> {
    admin_service::delete_user(&state.db, &admin, path.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(serde_json::json!({ "deleted": true }))))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/admin")
            .route("/auth/status", web::get().to(auth_status))
            .route("/auth/login", web::post().to(admin_login))
            .route("/auth/me", web::get().to(admin_me))
            .route("/oidc", web::get().to(get_oidc_config))
            .route("/oidc", web::put().to(update_oidc_config))
            .route("/oidc/test", web::post().to(test_oidc_discovery))
            .route("/users", web::get().to(list_users))
            .route("/users/{id}", web::get().to(get_user_detail))
            .route("/users/{id}/role", web::patch().to(update_user_role))
            .route("/users/{id}/clear-data", web::post().to(clear_user_data))
            .route("/users/{id}", web::delete().to(delete_user)),
    );
}
