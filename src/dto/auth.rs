use crate::entities::sea_orm_active_enums::UserRole;
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct UserProfile {
    pub id: i64,
    pub username: String,
    pub display_name: Option<String>,
    pub email: Option<String>,
    pub avatar_url: Option<String>,
    pub role: UserRole,
    pub oidc_issuer: Option<String>,
    pub oidc_sub: Option<String>,
    pub last_login_at: Option<DateTime<FixedOffset>>,
    pub created_at: DateTime<FixedOffset>,
}

#[derive(Debug, Serialize)]
pub struct OidcStatusResponse {
    pub enabled: bool,
    pub configured: bool,
    pub provider_name: String,
}

#[derive(Debug, Deserialize)]
pub struct OidcAuthorizeQuery {
    pub redirect: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct OidcAuthorizeResponse {
    pub authorize_url: String,
}

#[derive(Debug, Deserialize)]
pub struct OidcCallbackRequest {
    pub code: String,
    pub state: String,
}

#[derive(Debug, Serialize)]
pub struct OidcCallbackResponse {
    pub token: String,
    pub user: UserProfile,
    pub return_to: String,
}
