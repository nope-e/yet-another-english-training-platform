use crate::config::AppConfig;
use chrono::{DateTime, Utc};
use sea_orm::DatabaseConnection;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;

#[derive(Debug, Clone)]
pub struct PendingOidcState {
    pub nonce: String,
    pub code_verifier: String,
    pub redirect_uri: String,
    pub resource: Option<String>,
    pub return_to: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
    pub config: Arc<AppConfig>,
    pub http_client: reqwest::Client,
    pub oidc_states: Arc<RwLock<HashMap<String, PendingOidcState>>>,
}

impl AppState {
    pub fn new(db: DatabaseConnection, config: AppConfig) -> Self {
        let http_client = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .user_agent("yet-another-english-training-platform/0.1")
            .build()
            .expect("Failed to build reqwest HTTP client");

        Self {
            db,
            config: Arc::new(config),
            http_client,
            oidc_states: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}
