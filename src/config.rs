use anyhow::{Context, Result};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub database_url: String,
    pub host: String,
    pub port: u16,
    pub jwt_secret: String,
    pub jwt_expire_hours: i64,
    pub data_dir: PathBuf,
    pub frontend_dist: PathBuf,
    pub audio_public_base_url: Option<String>,
    pub cors_origins: Vec<String>,
    pub auto_migrate: bool,
    pub admin_password: Option<String>,
}

impl AppConfig {
    pub fn from_env() -> Result<Self> {
        let _ = dotenvy::dotenv();

        let database_url = std::env::var("DATABASE_URL")
            .context("DATABASE_URL environment variable is required")?;
        let host = std::env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
        let port = std::env::var("PORT")
            .unwrap_or_else(|_| "8080".to_string())
            .parse::<u16>()
            .context("PORT must be a valid u16")?;
        let jwt_secret = std::env::var("JWT_SECRET")
            .unwrap_or_else(|_| "dev-cet-platform-jwt-secret-please-change".to_string());
        let jwt_expire_hours = std::env::var("JWT_EXPIRE_HOURS")
            .unwrap_or_else(|_| "168".to_string())
            .parse::<i64>()
            .context("JWT_EXPIRE_HOURS must be an integer")?;

        let data_dir = PathBuf::from(
            std::env::var("DATA_DIR").unwrap_or_else(|_| "./data".to_string()),
        );
        let frontend_dist = PathBuf::from(
            std::env::var("FRONTEND_DIST").unwrap_or_else(|_| "frontend/dist".to_string()),
        );
        let audio_public_base_url = std::env::var("AUDIO_PUBLIC_BASE_URL")
            .ok()
            .map(|v| v.trim().trim_end_matches('/').to_string())
            .filter(|v| !v.is_empty());

        let cors_origins = std::env::var("CORS_ORIGINS")
            .unwrap_or_else(|_| "http://localhost:5173,http://127.0.0.1:5173".to_string())
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        let auto_migrate = std::env::var("AUTO_MIGRATE")
            .unwrap_or_else(|_| "true".to_string())
            .eq_ignore_ascii_case("true");

        let admin_password = std::env::var("ADMIN_PASSWORD")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());

        Ok(Self {
            database_url,
            host,
            port,
            jwt_secret,
            jwt_expire_hours,
            data_dir,
            frontend_dist,
            audio_public_base_url,
            cors_origins,
            auto_migrate,
            admin_password,
        })
    }

    pub fn build_audio_url(&self, asset_id: i64, storage_path: &str) -> String {
        if let Some(base) = &self.audio_public_base_url {
            format!("{}/{}", base, storage_path.trim_start_matches('/'))
        } else {
            format!("/api/v1/audio/{}", asset_id)
        }
    }
}
