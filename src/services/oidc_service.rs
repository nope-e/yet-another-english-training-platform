use crate::auth::jwt;
use crate::dto::admin::TestOidcDiscoveryResponse;
use crate::dto::auth::{OidcAuthorizeResponse, OidcCallbackResponse, OidcStatusResponse};
use crate::entities::oidc_configs;
use crate::entities::sea_orm_active_enums::UserRole;
use crate::entities::users;
use crate::error::{AppError, AppResult};
use crate::services::auth_service::to_profile;
use crate::state::{AppState, PendingOidcState};
use anyhow::Context;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, decode_header, jwk::JwkSet, DecodingKey, Validation};
use rand::RngCore;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter,
    Set,
};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use url::Url;

const OIDC_CONFIG_ROW_ID: i16 = 1;
const OIDC_STATE_TTL_MINUTES: i64 = 10;

#[derive(Debug, Deserialize)]
pub struct OidcDiscoveryDocument {
    pub issuer: String,
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    #[serde(default)]
    pub userinfo_endpoint: Option<String>,
    pub jwks_uri: String,
    #[serde(default)]
    pub scopes_supported: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct OidcTokenResponse {
    access_token: Option<String>,
    id_token: Option<String>,
    scope: Option<String>,
    #[allow(dead_code)]
    token_type: Option<String>,
}

#[derive(Debug, Deserialize)]
struct IdTokenClaims {
    sub: String,
    nonce: Option<String>,
    preferred_username: Option<String>,
    /// Logto puts `username` in id_token when `profile` scope is requested
    username: Option<String>,
    name: Option<String>,
    nickname: Option<String>,
    email: Option<String>,
    picture: Option<String>,
    scope: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AccessTokenClaims {
    sub: Option<String>,
    scope: Option<String>,
    #[serde(default)]
    scp: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct UserInfoClaims {
    sub: Option<String>,
    preferred_username: Option<String>,
    username: Option<String>,
    name: Option<String>,
    nickname: Option<String>,
    email: Option<String>,
    picture: Option<String>,
}

pub async fn get_or_create_oidc_config(db: &DatabaseConnection) -> AppResult<oidc_configs::Model> {
    if let Some(cfg) = oidc_configs::Entity::find_by_id(OIDC_CONFIG_ROW_ID)
        .one(db)
        .await?
    {
        return Ok(cfg);
    }

    let active = oidc_configs::ActiveModel {
        id: Set(OIDC_CONFIG_ROW_ID),
        ..Default::default()
    };
    let inserted = active.insert(db).await?;
    Ok(inserted)
}

pub fn is_oidc_configured(cfg: &oidc_configs::Model) -> bool {
    !cfg.issuer_url.trim().is_empty()
        && !cfg.client_id.trim().is_empty()
        && !cfg.redirect_uri.trim().is_empty()
}

pub async fn get_public_status(db: &DatabaseConnection) -> AppResult<OidcStatusResponse> {
    let cfg = get_or_create_oidc_config(db).await?;
    let configured = is_oidc_configured(&cfg);
    Ok(OidcStatusResponse {
        enabled: cfg.enabled && configured,
        configured,
        provider_name: if cfg.provider_name.trim().is_empty() {
            "OIDC 单点登录".to_string()
        } else {
            cfg.provider_name
        },
    })
}

pub async fn fetch_discovery(
    http: &reqwest::Client,
    issuer_url: &str,
) -> AppResult<OidcDiscoveryDocument> {
    let trimmed = issuer_url.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Err(AppError::Validation("Issuer URL 不能为空".into()));
    }
    let parsed = Url::parse(trimmed)
        .map_err(|_| AppError::Validation("Issuer URL 格式不正确，需包含 http:// 或 https://".into()))?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err(AppError::Validation("Issuer URL 必须以 http:// 或 https:// 开头".into()));
    }

    let well_known_url = format!("{}/.well-known/openid-configuration", trimmed);
    let resp = http
        .get(&well_known_url)
        .send()
        .await
        .map_err(|e| AppError::BadRequest(format!("无法连接到 OIDC Discovery 地址 ({well_known_url}): {e}")))?;

    if !resp.status().is_success() {
        return Err(AppError::BadRequest(format!(
            "OIDC Discovery 请求失败，HTTP 状态码: {}",
            resp.status()
        )));
    }

    let doc: OidcDiscoveryDocument = resp
        .json()
        .await
        .map_err(|e| AppError::BadRequest(format!("OIDC Discovery 响应 JSON 解析失败: {e}")))?;

    Ok(doc)
}

pub async fn test_discovery(
    http: &reqwest::Client,
    issuer_url: &str,
) -> AppResult<TestOidcDiscoveryResponse> {
    let doc = fetch_discovery(http, issuer_url).await?;
    Ok(TestOidcDiscoveryResponse {
        issuer: doc.issuer,
        authorization_endpoint: doc.authorization_endpoint,
        token_endpoint: doc.token_endpoint,
        userinfo_endpoint: doc.userinfo_endpoint,
        jwks_uri: doc.jwks_uri,
        scopes_supported: doc.scopes_supported,
    })
}

fn random_base64url(len: usize) -> String {
    let mut bytes = vec![0u8; len];
    rand::thread_rng().fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

fn sanitize_return_to(redirect: Option<String>) -> String {
    let Some(raw) = redirect else {
        return "/papers".to_string();
    };
    let trimmed = raw.trim();
    if trimmed.starts_with('/') && !trimmed.starts_with("//") {
        trimmed.to_string()
    } else {
        "/papers".to_string()
    }
}

fn parse_scope_tokens(raw: &str) -> Vec<String> {
    raw.split(|c: char| c.is_whitespace() || c == ',' || c == ';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

fn build_requested_scopes(cfg: &oidc_configs::Model) -> String {
    let base = if cfg.scopes.trim().is_empty() {
        "openid profile email"
    } else {
        cfg.scopes.trim()
    };

    let mut ordered: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    for source in [base, cfg.user_scope.as_str(), cfg.admin_scope.as_str()] {
        for s in parse_scope_tokens(source) {
            if seen.insert(s.clone()) {
                ordered.push(s);
            }
        }
    }

    if !seen.contains("openid") {
        ordered.insert(0, "openid".to_string());
    }

    ordered.join(" ")
}

pub async fn start_authorize(
    state: &AppState,
    redirect: Option<String>,
) -> AppResult<OidcAuthorizeResponse> {
    let cfg = get_or_create_oidc_config(&state.db).await?;
    if !cfg.enabled {
        return Err(AppError::BadRequest("OIDC 登录尚未启用，请联系管理员在后台开启".into()));
    }
    if !is_oidc_configured(&cfg) {
        return Err(AppError::BadRequest("OIDC 配置不完整，请联系管理员在后台完善配置".into()));
    }

    let doc = fetch_discovery(&state.http_client, &cfg.issuer_url).await?;

    let state_token = random_base64url(32);
    let nonce = random_base64url(32);
    let code_verifier = random_base64url(48);
    let challenge_hash = Sha256::digest(code_verifier.as_bytes());
    let code_challenge = URL_SAFE_NO_PAD.encode(challenge_hash);

    let scopes = build_requested_scopes(&cfg);
    let resource = {
        let r = cfg.resource.trim();
        if r.is_empty() {
            None
        } else {
            Some(r.to_string())
        }
    };

    let mut auth_url = Url::parse(&doc.authorization_endpoint)
        .map_err(|e| AppError::BadRequest(format!("OIDC authorization_endpoint 无效: {e}")))?;
    {
        let mut pairs = auth_url.query_pairs_mut();
        pairs
            .append_pair("response_type", "code")
            .append_pair("client_id", cfg.client_id.trim())
            .append_pair("redirect_uri", cfg.redirect_uri.trim())
            .append_pair("scope", &scopes)
            .append_pair("state", &state_token)
            .append_pair("nonce", &nonce)
            .append_pair("code_challenge", &code_challenge)
            .append_pair("code_challenge_method", "S256");
        if let Some(ref res) = resource {
            pairs.append_pair("resource", res);
        }
    }

    let return_to = sanitize_return_to(redirect);
    let now = Utc::now();
    {
        let mut guard = state.oidc_states.write().await;
        let cutoff = now - Duration::minutes(OIDC_STATE_TTL_MINUTES);
        guard.retain(|_, v| v.created_at > cutoff);
        guard.insert(
            state_token,
            PendingOidcState {
                nonce,
                code_verifier,
                redirect_uri: cfg.redirect_uri.trim().to_string(),
                resource,
                return_to,
                created_at: now,
            },
        );
    }

    Ok(OidcAuthorizeResponse {
        authorize_url: auth_url.to_string(),
    })
}

pub async fn handle_callback(
    state: &AppState,
    code: String,
    state_param: String,
) -> AppResult<OidcCallbackResponse> {
    if code.trim().is_empty() || state_param.trim().is_empty() {
        return Err(AppError::BadRequest("缺少 OIDC 回调参数 code 或 state".into()));
    }

    let pending = {
        let mut guard = state.oidc_states.write().await;
        guard.remove(state_param.trim())
    }
    .ok_or_else(|| AppError::Unauthorized("OIDC 登录状态无效或已过期，请重新发起登录".into()))?;

    if Utc::now() - pending.created_at > Duration::minutes(OIDC_STATE_TTL_MINUTES) {
        return Err(AppError::Unauthorized("OIDC 登录已超时，请重新发起登录".into()));
    }

    let cfg = get_or_create_oidc_config(&state.db).await?;
    if !cfg.enabled || !is_oidc_configured(&cfg) {
        return Err(AppError::BadRequest("OIDC 登录当前未启用或配置不完整".into()));
    }

    let doc = fetch_discovery(&state.http_client, &cfg.issuer_url).await?;

    // Exchange authorization code for tokens (including RFC 8707 resource when configured)
    let mut form_params = vec![
        ("grant_type", "authorization_code".to_string()),
        ("code", code.trim().to_string()),
        ("redirect_uri", pending.redirect_uri.clone()),
        ("client_id", cfg.client_id.trim().to_string()),
        ("code_verifier", pending.code_verifier.clone()),
    ];
    if !cfg.client_secret.trim().is_empty() {
        form_params.push(("client_secret", cfg.client_secret.trim().to_string()));
    }
    if let Some(ref res) = pending.resource {
        form_params.push(("resource", res.clone()));
    }

    let token_resp = state
        .http_client
        .post(&doc.token_endpoint)
        .form(&form_params)
        .send()
        .await
        .map_err(|e| AppError::BadRequest(format!("调用 OIDC Token 接口失败: {e}")))?;

    if !token_resp.status().is_success() {
        let status = token_resp.status();
        let body = token_resp.text().await.unwrap_or_default();
        tracing::warn!(status = %status, body = %body, "OIDC token exchange failed");
        return Err(AppError::Unauthorized(format!(
            "OIDC 令牌交换失败 (HTTP {status})，请检查 Client ID / Secret、Resource 及回调地址配置"
        )));
    }

    let tokens: OidcTokenResponse = token_resp
        .json()
        .await
        .map_err(|e| AppError::BadRequest(format!("OIDC Token 响应解析失败: {e}")))?;

    let id_token = tokens
        .id_token
        .as_deref()
        .ok_or_else(|| AppError::Unauthorized("OIDC 提供商未返回 id_token，请确保 scopes 包含 openid".into()))?;

    // Fetch JWKS once to verify id_token and (when resource is configured) JWT access_token
    let jwks = fetch_jwks(&state.http_client, &doc.jwks_uri).await?;

    let id_claims = verify_id_token(
        &jwks,
        id_token,
        &doc.issuer,
        cfg.client_id.trim(),
        &pending.nonce,
    )?;

    // Resolve granted scopes (strictly from JWKS-verified JWT access_token when resource is set)
    let granted_scopes = resolve_granted_scopes(
        &jwks,
        &doc.issuer,
        pending.resource.as_deref(),
        &tokens,
        &id_claims,
    )?;

    // Enforce RBAC scope access gate before creating/updating local user
    let rbac = evaluate_scope_rbac(&cfg, &granted_scopes);
    if !rbac.allowed {
        return Err(AppError::Forbidden(format!(
            "当前账号无权访问本平台（需要权限 scope: {}）",
            cfg.user_scope.trim()
        )));
    }

    // Enrich profile with UserInfo if helpful (best-effort; resource-scoped JWTs may not work on userinfo)
    let mut preferred_username = id_claims
        .preferred_username
        .clone()
        .or_else(|| id_claims.username.clone());
    let mut display_name = id_claims.name.clone().or_else(|| id_claims.nickname.clone());
    let mut email = id_claims.email.clone();
    let mut avatar_url = id_claims.picture.clone();

    if (preferred_username.is_none() || email.is_none() || display_name.is_none())
        && let (Some(userinfo_url), Some(access_token)) =
            (doc.userinfo_endpoint.as_deref(), tokens.access_token.as_deref())
        && let Ok(resp) = state
            .http_client
            .get(userinfo_url)
            .bearer_auth(access_token)
            .send()
            .await
        && resp.status().is_success()
        && let Ok(info) = resp.json::<UserInfoClaims>().await
    {
        if info.sub.as_deref().is_none() || info.sub.as_deref() == Some(id_claims.sub.as_str()) {
            if preferred_username.is_none() {
                preferred_username = info.preferred_username.or(info.username);
            }
            if display_name.is_none() {
                display_name = info.name.or(info.nickname);
            }
            if email.is_none() {
                email = info.email;
            }
            if avatar_url.is_none() {
                avatar_url = info.picture;
            }
        }
    }

    let email = email
        .map(|e| e.trim().to_lowercase())
        .filter(|e| !e.is_empty() && e.len() <= 255);
    let display_name = display_name
        .map(|s| s.trim().chars().take(128).collect::<String>())
        .filter(|s| !s.is_empty());
    let avatar_url = avatar_url
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let user = upsert_oidc_user(
        &state.db,
        &cfg,
        &doc.issuer,
        &id_claims.sub,
        preferred_username,
        display_name,
        email,
        avatar_url,
        rbac.is_admin_by_scope,
    )
    .await?;

    let token = jwt::issue_token(
        user.id,
        &user.username,
        user.role.clone(),
        &state.config.jwt_secret,
        state.config.jwt_expire_hours,
    )
    .context("Failed to issue JWT after OIDC login")?;

    Ok(OidcCallbackResponse {
        token,
        user: to_profile(user),
        return_to: pending.return_to,
    })
}

async fn fetch_jwks(http: &reqwest::Client, jwks_uri: &str) -> AppResult<JwkSet> {
    let jwks_resp = http
        .get(jwks_uri)
        .send()
        .await
        .map_err(|e| AppError::BadRequest(format!("无法获取 OIDC JWKS ({jwks_uri}): {e}")))?;

    if !jwks_resp.status().is_success() {
        return Err(AppError::BadRequest(format!(
            "获取 OIDC JWKS 失败 (HTTP {})",
            jwks_resp.status()
        )));
    }

    jwks_resp
        .json::<JwkSet>()
        .await
        .map_err(|e| AppError::BadRequest(format!("OIDC JWKS 解析失败: {e}")))
}

fn find_decoding_key(jwks: &JwkSet, kid: Option<&str>) -> AppResult<DecodingKey> {
    let jwk = if let Some(kid) = kid {
        jwks.find(kid)
            .ok_or_else(|| AppError::Unauthorized(format!("JWKS 中未找到匹配的密钥 kid={kid}")))?
    } else {
        jwks.keys
            .first()
            .ok_or_else(|| AppError::Unauthorized("OIDC JWKS 中没有可用公钥".into()))?
    };

    DecodingKey::from_jwk(jwk)
        .map_err(|e| AppError::Unauthorized(format!("无法从 JWK 构建验签密钥: {e}")))
}

fn verify_id_token(
    jwks: &JwkSet,
    id_token: &str,
    expected_issuer: &str,
    expected_audience: &str,
    expected_nonce: &str,
) -> AppResult<IdTokenClaims> {
    let header = decode_header(id_token)
        .map_err(|e| AppError::Unauthorized(format!("无效的 id_token 头部: {e}")))?;
    let decoding_key = find_decoding_key(jwks, header.kid.as_deref())?;

    let mut validation = Validation::new(header.alg);
    validation.set_audience(&[expected_audience]);
    validation.set_issuer(&[expected_issuer]);
    validation.leeway = 60;

    let token_data = decode::<IdTokenClaims>(id_token, &decoding_key, &validation)
        .map_err(|e| AppError::Unauthorized(format!("id_token 校验失败: {e}")))?;

    if let Some(ref token_nonce) = token_data.claims.nonce
        && token_nonce != expected_nonce
    {
        return Err(AppError::Unauthorized("id_token nonce 校验不匹配".into()));
    }

    Ok(token_data.claims)
}

fn verify_jwt_access_token(
    jwks: &JwkSet,
    access_token: &str,
    expected_issuer: &str,
    expected_resource: &str,
    expected_sub: &str,
) -> AppResult<AccessTokenClaims> {
    let header = decode_header(access_token).map_err(|e| {
        AppError::Unauthorized(format!(
            "access_token 不是有效的 JWT（请确认已在 IdP 中配置对应 API Resource）: {e}"
        ))
    })?;
    let decoding_key = find_decoding_key(jwks, header.kid.as_deref())?;

    let mut validation = Validation::new(header.alg);
    validation.set_audience(&[expected_resource]);
    validation.set_issuer(&[expected_issuer]);
    validation.leeway = 60;

    let token_data = decode::<AccessTokenClaims>(access_token, &decoding_key, &validation)
        .map_err(|e| AppError::Unauthorized(format!("JWT access_token 校验失败: {e}")))?;

    if let Some(ref at_sub) = token_data.claims.sub
        && at_sub != expected_sub
    {
        return Err(AppError::Unauthorized("access_token 与 id_token 的 sub 不一致".into()));
    }

    Ok(token_data.claims)
}

fn resolve_granted_scopes(
    jwks: &JwkSet,
    expected_issuer: &str,
    expected_resource: Option<&str>,
    tokens: &OidcTokenResponse,
    id_claims: &IdTokenClaims,
) -> AppResult<HashSet<String>> {
    let mut scopes = HashSet::new();

    if let Some(resource) = expected_resource {
        let access_token = tokens.access_token.as_deref().ok_or_else(|| {
            AppError::Unauthorized("配置了 API Resource 但 OIDC 未返回 access_token".into())
        })?;
        let at_claims =
            verify_jwt_access_token(jwks, access_token, expected_issuer, resource, &id_claims.sub)?;
        if let Some(ref s) = at_claims.scope {
            scopes.extend(parse_scope_tokens(s));
        }
        scopes.extend(at_claims.scp);
        return Ok(scopes);
    }

    // Fallback when no RFC 8707 resource is configured: collect from token response & id_token
    if let Some(ref s) = tokens.scope {
        scopes.extend(parse_scope_tokens(s));
    }
    if let Some(ref s) = id_claims.scope {
        scopes.extend(parse_scope_tokens(s));
    }
    Ok(scopes)
}

#[derive(Debug, PartialEq, Eq)]
struct ScopeRbacDecision {
    allowed: bool,
    is_admin_by_scope: bool,
}

fn evaluate_scope_rbac(
    cfg: &oidc_configs::Model,
    granted_scopes: &HashSet<String>,
) -> ScopeRbacDecision {
    let admin_scopes = parse_scope_tokens(&cfg.admin_scope);
    let user_scopes = parse_scope_tokens(&cfg.user_scope);

    let is_admin_by_scope =
        !admin_scopes.is_empty() && admin_scopes.iter().any(|s| granted_scopes.contains(s));
    let has_user_scope =
        !user_scopes.is_empty() && user_scopes.iter().any(|s| granted_scopes.contains(s));

    let allowed = if user_scopes.is_empty() {
        true
    } else {
        has_user_scope || is_admin_by_scope
    };

    ScopeRbacDecision {
        allowed,
        is_admin_by_scope,
    }
}

fn parse_csv_list(raw: &str) -> Vec<String> {
    raw.split([',', ';', '\n', '\r'])
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty())
        .collect()
}

fn should_be_admin_by_list(cfg: &oidc_configs::Model, sub: &str, email: Option<&str>) -> bool {
    let admin_subs = parse_csv_list(&cfg.admin_subjects);
    if admin_subs.iter().any(|s| s == &sub.to_lowercase()) {
        return true;
    }
    if let Some(em) = email {
        let admin_emails = parse_csv_list(&cfg.admin_emails);
        if admin_emails.iter().any(|e| e == &em.to_lowercase()) {
            return true;
        }
    }
    false
}

fn sanitize_username_candidate(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-' || *c == '.')
        .take(48)
        .collect();
    if cleaned.len() >= 2 {
        cleaned
    } else {
        format!("user_{}", &random_base64url(6))
    }
}

async fn generate_unique_username(
    db: &DatabaseConnection,
    preferred: Option<&str>,
    email: Option<&str>,
    display_name: Option<&str>,
    sub: &str,
) -> AppResult<String> {
    let base_raw = preferred
        .filter(|s| !s.trim().is_empty())
        .or_else(|| email.and_then(|e| e.split('@').next()).filter(|s| !s.is_empty()))
        .or_else(|| display_name.filter(|s| !s.trim().is_empty()))
        .unwrap_or(sub);

    let base = sanitize_username_candidate(base_raw);
    let exists = users::Entity::find()
        .filter(users::Column::Username.eq(&base))
        .one(db)
        .await?
        .is_some();
    if !exists {
        return Ok(base);
    }

    for _ in 0..8 {
        let suffix = random_base64url(4);
        let candidate = format!("{}_{}", &base.chars().take(48).collect::<String>(), suffix);
        let taken = users::Entity::find()
            .filter(users::Column::Username.eq(&candidate))
            .one(db)
            .await?
            .is_some();
        if !taken {
            return Ok(candidate);
        }
    }

    Ok(format!("oidc_{}", random_base64url(12)))
}

#[allow(clippy::too_many_arguments)]
async fn upsert_oidc_user(
    db: &DatabaseConnection,
    cfg: &oidc_configs::Model,
    issuer: &str,
    sub: &str,
    preferred_username: Option<String>,
    display_name: Option<String>,
    email: Option<String>,
    avatar_url: Option<String>,
    is_admin_by_scope: bool,
) -> AppResult<users::Model> {
    let now = Utc::now().fixed_offset();
    let is_admin_by_rule = is_admin_by_scope || should_be_admin_by_list(cfg, sub, email.as_deref());
    let has_admin_rules = !parse_scope_tokens(&cfg.admin_scope).is_empty()
        || !parse_csv_list(&cfg.admin_emails).is_empty()
        || !parse_csv_list(&cfg.admin_subjects).is_empty();

    let existing = users::Entity::find()
        .filter(users::Column::OidcIssuer.eq(issuer))
        .filter(users::Column::OidcSub.eq(sub))
        .one(db)
        .await?;

    if let Some(user) = existing {
        let mut active: users::ActiveModel = user.clone().into();
        active.last_login_at = Set(Some(now));
        if display_name.is_some() {
            active.display_name = Set(display_name);
        }
        if avatar_url.is_some() {
            active.avatar_url = Set(avatar_url);
        }
        if let Some(ref em) = email
            && user.email.as_deref() != Some(em.as_str())
        {
            let conflict = users::Entity::find()
                .filter(users::Column::Email.eq(em))
                .filter(users::Column::Id.ne(user.id))
                .one(db)
                .await?;
            if conflict.is_none() {
                active.email = Set(Some(em.clone()));
            } else {
                tracing::warn!(user_id = user.id, email = %em, "Skipped updating OIDC email due to uniqueness conflict");
            }
        }

        if cfg.sync_role_on_login && has_admin_rules {
            let desired_role = if is_admin_by_rule {
                UserRole::Admin
            } else {
                UserRole::User
            };
            if user.role != desired_role {
                active.role = Set(desired_role);
            }
        } else if user.role != UserRole::Admin && is_admin_by_rule {
            active.role = Set(UserRole::Admin);
        }

        let updated = active.update(db).await?;
        return Ok(updated);
    }

    // New user via OIDC
    let username = generate_unique_username(
        db,
        preferred_username.as_deref(),
        email.as_deref(),
        display_name.as_deref(),
        sub,
    )
    .await?;

    let safe_email = if let Some(ref em) = email {
        let conflict = users::Entity::find()
            .filter(users::Column::Email.eq(em))
            .one(db)
            .await?;
        if conflict.is_none() {
            Some(em.clone())
        } else {
            tracing::warn!(email = %em, "OIDC email already taken by another user; creating account without email");
            None
        }
    } else {
        None
    };

    let mut role = if is_admin_by_rule {
        UserRole::Admin
    } else {
        UserRole::User
    };

    if role != UserRole::Admin && cfg.auto_promote_first_user {
        let admin_count = users::Entity::find()
            .filter(users::Column::Role.eq(UserRole::Admin))
            .count(db)
            .await?;
        if admin_count == 0 {
            role = UserRole::Admin;
            tracing::info!(username = %username, "Auto-promoted first OIDC user to admin");
        }
    }

    let active = users::ActiveModel {
        username: Set(username),
        email: Set(safe_email),
        role: Set(role),
        oidc_issuer: Set(Some(issuer.to_string())),
        oidc_sub: Set(Some(sub.to_string())),
        display_name: Set(display_name),
        avatar_url: Set(avatar_url),
        last_login_at: Set(Some(now)),
        ..Default::default()
    };

    let created = active.insert(db).await?;
    Ok(created)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mock_cfg(scopes: &str, user_scope: &str, admin_scope: &str) -> oidc_configs::Model {
        oidc_configs::Model {
            id: 1,
            enabled: true,
            provider_name: "Logto".into(),
            issuer_url: "https://auth.example.com/oidc".into(),
            client_id: "cid".into(),
            client_secret: String::new(),
            redirect_uri: "http://localhost:5173/auth/oidc/callback".into(),
            scopes: scopes.into(),
            resource: "https://api.yaet.local".into(),
            user_scope: user_scope.into(),
            admin_scope: admin_scope.into(),
            sync_role_on_login: true,
            disable_password_login_when_admin_exists: true,
            auto_promote_first_user: false,
            admin_emails: String::new(),
            admin_subjects: String::new(),
            updated_at: Utc::now().fixed_offset(),
        }
    }

    #[test]
    fn builds_deduplicated_requested_scopes_with_rbac_scopes() {
        let cfg = mock_cfg("openid profile email", "yaet:read", "yaet:edit");
        assert_eq!(
            build_requested_scopes(&cfg),
            "openid profile email yaet:read yaet:edit"
        );

        let cfg_dup = mock_cfg("openid profile yaet:read", "yaet:read", "yaet:edit");
        assert_eq!(
            build_requested_scopes(&cfg_dup),
            "openid profile yaet:read yaet:edit"
        );
    }

    #[test]
    fn evaluates_logto_scope_rbac_decisions() {
        let cfg = mock_cfg("openid profile email", "yaet:read", "yaet:edit");

        let no_perm: HashSet<String> = HashSet::new();
        assert_eq!(
            evaluate_scope_rbac(&cfg, &no_perm),
            ScopeRbacDecision {
                allowed: false,
                is_admin_by_scope: false,
            }
        );

        let read_only: HashSet<String> = ["yaet:read".to_string()].into_iter().collect();
        assert_eq!(
            evaluate_scope_rbac(&cfg, &read_only),
            ScopeRbacDecision {
                allowed: true,
                is_admin_by_scope: false,
            }
        );

        let edit_only: HashSet<String> = ["yaet:edit".to_string()].into_iter().collect();
        assert_eq!(
            evaluate_scope_rbac(&cfg, &edit_only),
            ScopeRbacDecision {
                allowed: true,
                is_admin_by_scope: true,
            }
        );
    }
}
