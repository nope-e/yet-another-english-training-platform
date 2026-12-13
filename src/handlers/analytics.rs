use crate::auth::extractor::AuthUser;
use crate::dto::common::ApiResponse;
use crate::entities::sea_orm_active_enums::ExamType;
use crate::error::AppResult;
use crate::services::analytics_service;
use crate::state::AppState;
use actix_web::{web, HttpResponse};
use serde::Deserialize;

#[derive(Deserialize)]
struct AnalyticsQuery {
    exam_type: Option<ExamType>,
}

async fn overview(
    state: web::Data<AppState>,
    user: AuthUser,
    query: web::Query<AnalyticsQuery>,
) -> AppResult<HttpResponse> {
    let data = analytics_service::get_overview(&state.db, user.user_id, query.exam_type).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(data)))
}

async fn trends(
    state: web::Data<AppState>,
    user: AuthUser,
    query: web::Query<AnalyticsQuery>,
) -> AppResult<HttpResponse> {
    let data =
        analytics_service::get_score_trends(&state.db, user.user_id, query.exam_type).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(data)))
}

async fn weakness(
    state: web::Data<AppState>,
    user: AuthUser,
    query: web::Query<AnalyticsQuery>,
) -> AppResult<HttpResponse> {
    let data =
        analytics_service::get_weakness_breakdown(&state.db, user.user_id, query.exam_type).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(data)))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/analytics")
            .route("/overview", web::get().to(overview))
            .route("/trends", web::get().to(trends))
            .route("/weakness", web::get().to(weakness)),
    );
}
