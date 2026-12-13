use crate::auth::extractor::{AuthUser, OptionalAuthUser};
use crate::dto::common::ApiResponse;
use crate::dto::paper::{
    GenerateCustomPaperRequest, ListPapersQuery, SaveCustomPaperRequest,
};
use crate::error::AppResult;
use crate::services::paper_service;
use crate::state::AppState;
use actix_web::{web, HttpResponse};

async fn list_papers(
    state: web::Data<AppState>,
    user: OptionalAuthUser,
    query: web::Query<ListPapersQuery>,
) -> AppResult<HttpResponse> {
    let uid = user.0.map(|u| u.user_id);
    let data = paper_service::list_papers(&state.db, uid, query.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(data)))
}

async fn get_paper(
    state: web::Data<AppState>,
    user: OptionalAuthUser,
    path: web::Path<i64>,
) -> AppResult<HttpResponse> {
    let uid = user.0.map(|u| u.user_id);
    let data = paper_service::get_paper_detail(&state.db, uid, path.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(data)))
}

async fn get_paper_preview(
    state: web::Data<AppState>,
    user: OptionalAuthUser,
    path: web::Path<i64>,
) -> AppResult<HttpResponse> {
    let uid = user.0.map(|u| u.user_id);
    let data =
        paper_service::get_paper_preview(&state.db, &state.config, uid, path.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(data)))
}

async fn create_custom_paper(
    state: web::Data<AppState>,
    user: AuthUser,
    body: web::Json<SaveCustomPaperRequest>,
) -> AppResult<HttpResponse> {
    let data = paper_service::create_custom_paper(&state.db, user.user_id, body.into_inner()).await?;
    Ok(HttpResponse::Created().json(ApiResponse::ok(data)))
}

async fn generate_custom_paper(
    state: web::Data<AppState>,
    user: AuthUser,
    body: web::Json<GenerateCustomPaperRequest>,
) -> AppResult<HttpResponse> {
    let data =
        paper_service::generate_custom_paper(&state.db, user.user_id, body.into_inner()).await?;
    Ok(HttpResponse::Created().json(ApiResponse::ok(data)))
}

async fn update_custom_paper(
    state: web::Data<AppState>,
    user: AuthUser,
    path: web::Path<i64>,
    body: web::Json<SaveCustomPaperRequest>,
) -> AppResult<HttpResponse> {
    let data = paper_service::update_custom_paper(
        &state.db,
        user.user_id,
        path.into_inner(),
        body.into_inner(),
    )
    .await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(data)))
}

async fn delete_custom_paper(
    state: web::Data<AppState>,
    user: AuthUser,
    path: web::Path<i64>,
) -> AppResult<HttpResponse> {
    paper_service::delete_custom_paper(&state.db, user.user_id, path.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(serde_json::json!({ "deleted": true }))))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/papers")
            .route("", web::get().to(list_papers))
            .route("/custom", web::post().to(create_custom_paper))
            .route("/custom/generate", web::post().to(generate_custom_paper))
            .route("/custom/{id}", web::put().to(update_custom_paper))
            .route("/custom/{id}", web::delete().to(delete_custom_paper))
            .route("/{id}/preview", web::get().to(get_paper_preview))
            .route("/{id}", web::get().to(get_paper)),
    );
}
