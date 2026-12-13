use crate::auth::extractor::AuthUser;
use crate::dto::common::ApiResponse;
use crate::dto::practice::{
    CreateSessionRequest, ListSessionsQuery, SaveAnswersRequest, SelfGradeRequest,
    SubmitItemRequest, SubmitSessionRequest,
};
use crate::error::AppResult;
use crate::services::practice_service;
use crate::state::AppState;
use actix_web::{web, HttpResponse};

async fn create_session(
    state: web::Data<AppState>,
    user: AuthUser,
    body: web::Json<CreateSessionRequest>,
) -> AppResult<HttpResponse> {
    let data =
        practice_service::create_session(&state.db, &state.config, user.user_id, body.into_inner())
            .await?;
    Ok(HttpResponse::Created().json(ApiResponse::ok(data)))
}

async fn list_sessions(
    state: web::Data<AppState>,
    user: AuthUser,
    query: web::Query<ListSessionsQuery>,
) -> AppResult<HttpResponse> {
    let data = practice_service::list_sessions(&state.db, user.user_id, query.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(data)))
}

async fn get_session(
    state: web::Data<AppState>,
    user: AuthUser,
    path: web::Path<i64>,
) -> AppResult<HttpResponse> {
    let data =
        practice_service::get_session_detail(&state.db, &state.config, user.user_id, path.into_inner())
            .await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(data)))
}

async fn save_answers(
    state: web::Data<AppState>,
    user: AuthUser,
    path: web::Path<i64>,
    body: web::Json<SaveAnswersRequest>,
) -> AppResult<HttpResponse> {
    practice_service::save_answers(&state.db, user.user_id, path.into_inner(), body.into_inner())
        .await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(serde_json::json!({ "saved": true }))))
}

async fn submit_session(
    state: web::Data<AppState>,
    user: AuthUser,
    path: web::Path<i64>,
    body: web::Json<SubmitSessionRequest>,
) -> AppResult<HttpResponse> {
    let data = practice_service::submit_session(
        &state.db,
        &state.config,
        user.user_id,
        path.into_inner(),
        body.into_inner(),
    )
    .await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(data)))
}

async fn submit_item(
    state: web::Data<AppState>,
    user: AuthUser,
    path: web::Path<(i64, i64)>,
    body: web::Json<SubmitItemRequest>,
) -> AppResult<HttpResponse> {
    let (session_id, item_id) = path.into_inner();
    let data = practice_service::submit_session_item(
        &state.db,
        &state.config,
        user.user_id,
        session_id,
        item_id,
        body.into_inner(),
    )
    .await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(data)))
}

async fn self_grade(
    state: web::Data<AppState>,
    user: AuthUser,
    path: web::Path<(i64, i64)>,
    body: web::Json<SelfGradeRequest>,
) -> AppResult<HttpResponse> {
    let (session_id, answer_id) = path.into_inner();
    let data = practice_service::self_grade_answer(
        &state.db,
        &state.config,
        user.user_id,
        session_id,
        answer_id,
        body.into_inner(),
    )
    .await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(data)))
}

async fn abandon_session(
    state: web::Data<AppState>,
    user: AuthUser,
    path: web::Path<i64>,
) -> AppResult<HttpResponse> {
    practice_service::abandon_session(&state.db, user.user_id, path.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(serde_json::json!({ "abandoned": true }))))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/sessions")
            .route("", web::post().to(create_session))
            .route("", web::get().to(list_sessions))
            .route("/{id}", web::get().to(get_session))
            .route("/{id}/answers", web::put().to(save_answers))
            .route("/{id}/items/{item_id}/submit", web::post().to(submit_item))
            .route("/{id}/submit", web::post().to(submit_session))
            .route(
                "/{session_id}/answers/{answer_id}/self-grade",
                web::patch().to(self_grade),
            )
            .route("/{id}/abandon", web::post().to(abandon_session)),
    );
}
