use crate::auth::extractor::AuthUser;
use crate::dto::common::ApiResponse;
use crate::dto::review::{ReviewListQuery, UpdateReviewQuestionRequest, WrongDrillRequest};
use crate::error::AppResult;
use crate::services::review_service;
use crate::state::AppState;
use actix_web::{web, HttpResponse};

async fn list_review_questions(
    state: web::Data<AppState>,
    user: AuthUser,
    query: web::Query<ReviewListQuery>,
) -> AppResult<HttpResponse> {
    let data =
        review_service::list_review_questions(&state.db, user.user_id, query.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(data)))
}

async fn update_review_question(
    state: web::Data<AppState>,
    user: AuthUser,
    path: web::Path<i64>,
    body: web::Json<UpdateReviewQuestionRequest>,
) -> AppResult<HttpResponse> {
    let data = review_service::update_review_question(
        &state.db,
        user.user_id,
        path.into_inner(),
        body.into_inner(),
    )
    .await?;
    Ok(HttpResponse::Ok().json(ApiResponse::ok(data)))
}

async fn start_wrong_drill(
    state: web::Data<AppState>,
    user: AuthUser,
    body: web::Json<WrongDrillRequest>,
) -> AppResult<HttpResponse> {
    let data = review_service::start_wrong_book_drill(
        &state.db,
        &state.config,
        user.user_id,
        body.into_inner(),
    )
    .await?;
    Ok(HttpResponse::Created().json(ApiResponse::ok(data)))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/review")
            .route("/questions", web::get().to(list_review_questions))
            .route("/questions/{id}", web::patch().to(update_review_question))
            .route("/drill", web::post().to(start_wrong_drill)),
    );
}
