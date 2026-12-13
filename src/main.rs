use actix_cors::Cors;
use actix_web::{http::header, middleware::Logger, web, App, HttpServer};
use anyhow::{Context, Result};
use migration::{Migrator, MigratorTrait};
use yet_another_english_training_platform::config::AppConfig;
use yet_another_english_training_platform::db::init_db;
use yet_another_english_training_platform::handlers::configure_routes;
use yet_another_english_training_platform::services::auth_service;
use yet_another_english_training_platform::state::AppState;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

#[actix_web::main]
async fn main() -> Result<()> {
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(fmt::layer())
        .init();

    let config = AppConfig::from_env().context("Failed to load application configuration")?;
    let db = init_db(&config.database_url).await?;

    if config.auto_migrate {
        tracing::info!("Running SeaORM database migrations...");
        Migrator::up(&db, None)
            .await
            .context("Failed to run SeaORM database migrations")?;
    }

    if config.seed_demo_user
        && let Err(err) = auth_service::ensure_demo_user(&db).await
    {
        tracing::warn!(error = ?err, "Skipped seeding demo user");
    }

    let bind_addr = format!("{}:{}", config.host, config.port);
    let cors_origins = config.cors_origins.clone();
    let app_state = web::Data::new(AppState::new(db, config));

    tracing::info!("CET Practice Platform backend listening on http://{}", bind_addr);

    HttpServer::new(move || {
        let mut cors = Cors::default()
            .allowed_methods(vec!["GET", "POST", "PUT", "PATCH", "DELETE", "OPTIONS"])
            .allowed_headers(vec![
                header::AUTHORIZATION,
                header::ACCEPT,
                header::CONTENT_TYPE,
                header::RANGE,
            ])
            .expose_headers(vec![header::CONTENT_RANGE, header::ACCEPT_RANGES])
            .max_age(3600);

        if cors_origins.iter().any(|o| o == "*") {
            cors = cors.allow_any_origin();
        } else {
            for origin in &cors_origins {
                cors = cors.allowed_origin(origin);
            }
        }

        App::new()
            .wrap(Logger::default())
            .wrap(cors)
            .app_data(app_state.clone())
            .app_data(web::JsonConfig::default().limit(2 * 1024 * 1024))
            .configure(configure_routes)
    })
    .bind(&bind_addr)
    .with_context(|| format!("Failed to bind HTTP server to {}", bind_addr))?
    .run()
    .await
    .context("HTTP server exited unexpectedly")?;

    Ok(())
}
