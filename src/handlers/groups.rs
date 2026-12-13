use crate::auth::extractor::OptionalAuthUser;
use crate::dto::common::ApiResponse;
use crate::dto::group::ListGroupsQuery;
use crate::entities::sea_orm_active_enums::ExamType;
use crate::error::AppResult;
use crate::services::group_service;
use crate::state::AppState;
use actix_web::{web, HttpResponse};
use serde::Deserialize;

#[derive(Deserialize)]
struct FacetsQuery {
    exam_type: Option<ExamType>,
}

async fn list_groups(
    state: web::Data<AppState>,
    user: OptionalAuthUser,
    query: web::Query<ListGroupsQuery>,
) -> AppResult<HttpResponse> {
    let uid = user.0.map(|u| u.user_id);
    let data = group_service::list_groups(&state.db, uid, query.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(data)))
}

async fn get_facets(
    state: web::Data<AppState>,
    query: web::Query<FacetsQuery>,
) -> AppResult<HttpResponse> {
    let data = group_service::get_facets(&state.db, query.exam_type).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(data)))
}

async fn get_group_preview(
    state: web::Data<AppState>,
    path: web::Path<i64>,
) -> AppResult<HttpResponse> {
    let data = group_service::get_group_preview(&state.db, &state.config, path.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(data)))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/groups")
            .route("", web::get().to(list_groups))
            .route("/facets", web::get().to(get_facets))
            .route("/{id}/preview", web::get().to(get_group_preview)),
    );
}
