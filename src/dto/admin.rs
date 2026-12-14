use crate::entities::sea_orm_active_enums::{ExamType, PracticeMode, SessionStatus, UserRole};
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct AdminAuthStatusResponse {
    pub password_login_enabled: bool,
    pub password_login_locked_by_admin: bool,
    pub oidc_enabled: bool,
    pub provider_name: String,
}

#[derive(Debug, Deserialize)]
pub struct AdminLoginRequest {
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct AdminLoginResponse {
    pub token: String,
}

#[derive(Debug, Serialize)]
pub struct AdminMeResponse {
    pub is_admin: bool,
    pub user_id: i64,
    pub username: String,
    pub is_bootstrap_admin: bool,
}

#[derive(Debug, Serialize)]
pub struct AdminOidcConfigResponse {
    pub enabled: bool,
    pub provider_name: String,
    pub issuer_url: String,
    pub client_id: String,
    pub client_secret_set: bool,
    pub redirect_uri: String,
    pub scopes: String,
    pub resource: String,
    pub user_scope: String,
    pub admin_scope: String,
    pub sync_role_on_login: bool,
    pub disable_password_login_when_admin_exists: bool,
    pub auto_promote_first_user: bool,
    pub admin_emails: String,
    pub admin_subjects: String,
    pub updated_at: DateTime<FixedOffset>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateOidcConfigRequest {
    pub enabled: bool,
    pub provider_name: String,
    pub issuer_url: String,
    pub client_id: String,
    /// When `None` or empty string (and `clear_client_secret` is not true), keeps existing secret.
    pub client_secret: Option<String>,
    #[serde(default)]
    pub clear_client_secret: bool,
    pub redirect_uri: String,
    pub scopes: String,
    #[serde(default)]
    pub resource: String,
    #[serde(default)]
    pub user_scope: String,
    #[serde(default)]
    pub admin_scope: String,
    #[serde(default = "default_true")]
    pub sync_role_on_login: bool,
    #[serde(default = "default_true")]
    pub disable_password_login_when_admin_exists: bool,
    pub auto_promote_first_user: bool,
    pub admin_emails: String,
    pub admin_subjects: String,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Deserialize)]
pub struct TestOidcDiscoveryRequest {
    pub issuer_url: String,
}

#[derive(Debug, Serialize)]
pub struct TestOidcDiscoveryResponse {
    pub issuer: String,
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub userinfo_endpoint: Option<String>,
    pub jwks_uri: String,
    pub scopes_supported: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct AdminUserListQuery {
    pub keyword: Option<String>,
    pub role: Option<UserRole>,
    pub page: Option<u64>,
    pub page_size: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct AdminUserListItem {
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
    pub updated_at: DateTime<FixedOffset>,
    pub session_count: i64,
    pub answer_count: i64,
    pub custom_paper_count: i64,
    pub wrong_book_count: i64,
    pub bookmarked_count: i64,
}

#[derive(Debug, Serialize)]
pub struct AdminUserStats {
    pub total_sessions: i64,
    pub submitted_sessions: i64,
    pub in_progress_sessions: i64,
    pub total_answers: i64,
    pub correct_answers: i64,
    pub overall_accuracy: f64,
    pub average_scaled_score: Option<f64>,
    pub best_scaled_score: Option<f64>,
    pub total_elapsed_sec: i64,
    pub wrong_book_count: i64,
    pub bookmarked_count: i64,
    pub custom_paper_count: i64,
}

#[derive(Debug, Serialize)]
pub struct AdminUserSessionItem {
    pub id: i64,
    pub mode: PracticeMode,
    pub exam_type: ExamType,
    pub paper_id: Option<i64>,
    pub paper_title: Option<String>,
    pub status: SessionStatus,
    pub total_questions: i16,
    pub correct_count: i16,
    pub scaled_score: Option<f64>,
    pub elapsed_sec: i32,
    pub started_at: DateTime<FixedOffset>,
    pub submitted_at: Option<DateTime<FixedOffset>>,
}

#[derive(Debug, Serialize)]
pub struct AdminUserCustomPaperItem {
    pub id: i64,
    pub exam_type: ExamType,
    pub title: String,
    pub is_public: bool,
    pub time_limit_sec: Option<i32>,
    pub created_at: DateTime<FixedOffset>,
}

#[derive(Debug, Serialize)]
pub struct AdminUserDetailResponse {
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
    pub updated_at: DateTime<FixedOffset>,
    pub stats: AdminUserStats,
    pub recent_sessions: Vec<AdminUserSessionItem>,
    pub custom_papers: Vec<AdminUserCustomPaperItem>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateUserRoleRequest {
    pub role: UserRole,
}

#[derive(Debug, Serialize)]
pub struct ClearUserDataResponse {
    pub sessions_deleted: u64,
    pub answers_deleted: u64,
    pub stats_deleted: u64,
    pub custom_papers_deleted: u64,
}
