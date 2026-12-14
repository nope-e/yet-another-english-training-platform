pub mod admin;
pub mod analytics;
pub mod audio;
pub mod auth;
pub mod groups;
pub mod papers;
pub mod practice;
pub mod review;

use actix_web::{web, HttpResponse};

async fn health() -> HttpResponse {
    HttpResponse::Ok().json(serde_json::json!({
        "status": "ok",
        "service": "cet-practice-platform"
    }))
}

pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg.route("/health", web::get().to(health)).service(
        web::scope("/api/v1")
            .configure(auth::configure)
            .configure(admin::configure)
            .configure(papers::configure)
            .configure(groups::configure)
            .configure(practice::configure)
            .configure(review::configure)
            .configure(analytics::configure)
            .configure(audio::configure),
    );
}
