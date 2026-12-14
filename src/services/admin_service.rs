use crate::auth::extractor::AdminUser;
use crate::auth::jwt;
use crate::config::AppConfig;
use crate::dto::admin::{
    AdminAuthStatusResponse, AdminLoginRequest, AdminLoginResponse, AdminOidcConfigResponse,
    AdminUserCustomPaperItem, AdminUserDetailResponse, AdminUserListItem, AdminUserListQuery,
    AdminUserSessionItem, AdminUserStats, ClearUserDataResponse, UpdateOidcConfigRequest,
    UpdateUserRoleRequest,
};
use crate::dto::common::PageData;
use crate::entities::{
    oidc_configs, papers, practice_sessions,
    sea_orm_active_enums::{PaperType, SessionStatus, UserRole},
    user_answers, user_question_stats, users,
};
use crate::error::{AppError, AppResult};
use crate::services::oidc_service;
use anyhow::Context;
use rust_decimal::prelude::ToPrimitive;
use sea_orm::sea_query::extension::postgres::PgExpr;
use sea_orm::sea_query::Expr;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, DatabaseConnection, EntityTrait, PaginatorTrait,
    QueryFilter, QueryOrder, QuerySelect, Set, TransactionTrait,
};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use url::Url;

fn constant_time_eq(a: &str, b: &str) -> bool {
    let ha = Sha256::digest(a.as_bytes());
    let hb = Sha256::digest(b.as_bytes());
    let mut diff = 0u8;
    for (x, y) in ha.iter().zip(hb.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

pub async fn is_password_login_locked_by_admin(db: &DatabaseConnection) -> AppResult<bool> {
    let cfg = oidc_service::get_or_create_oidc_config(db).await?;
    if !cfg.disable_password_login_when_admin_exists {
        return Ok(false);
    }
    let admin_count = users::Entity::find()
        .filter(users::Column::Role.eq(UserRole::Admin))
        .count(db)
        .await?;
    Ok(admin_count > 0)
}

pub async fn get_admin_auth_status(
    db: &DatabaseConnection,
    config: &AppConfig,
) -> AppResult<AdminAuthStatusResponse> {
    let oidc_status = oidc_service::get_public_status(db).await?;
    let locked_by_admin = is_password_login_locked_by_admin(db).await?;
    Ok(AdminAuthStatusResponse {
        password_login_enabled: config.admin_password.is_some() && !locked_by_admin,
        password_login_locked_by_admin: locked_by_admin,
        oidc_enabled: oidc_status.enabled,
        provider_name: oidc_status.provider_name,
    })
}

pub async fn admin_password_login(
    db: &DatabaseConnection,
    config: &AppConfig,
    req: AdminLoginRequest,
) -> AppResult<AdminLoginResponse> {
    if is_password_login_locked_by_admin(db).await? {
        return Err(AppError::Forbidden(
            "系统已存在管理员账号，安全策略已禁用管理员密码登录，请使用 OIDC 管理员账号登录".into(),
        ));
    }

    let Some(expected) = config.admin_password.as_deref() else {
        return Err(AppError::Forbidden(
            "未配置 ADMIN_PASSWORD 环境变量，请使用管理员 OIDC 账号登录".into(),
        ));
    };

    if req.password.is_empty() || !constant_time_eq(&req.password, expected) {
        return Err(AppError::Unauthorized("管理员密码错误".into()));
    }

    let token = jwt::issue_token(
        0,
        "admin",
        UserRole::Admin,
        &config.jwt_secret,
        config.jwt_expire_hours.min(24),
    )
    .context("Failed to issue bootstrap admin JWT")?;

    Ok(AdminLoginResponse { token })
}

fn to_oidc_config_response(cfg: oidc_configs::Model) -> AdminOidcConfigResponse {
    AdminOidcConfigResponse {
        enabled: cfg.enabled,
        provider_name: cfg.provider_name,
        issuer_url: cfg.issuer_url,
        client_id: cfg.client_id,
        client_secret_set: !cfg.client_secret.trim().is_empty(),
        redirect_uri: cfg.redirect_uri,
        scopes: cfg.scopes,
        resource: cfg.resource,
        user_scope: cfg.user_scope,
        admin_scope: cfg.admin_scope,
        sync_role_on_login: cfg.sync_role_on_login,
        disable_password_login_when_admin_exists: cfg.disable_password_login_when_admin_exists,
        auto_promote_first_user: cfg.auto_promote_first_user,
        admin_emails: cfg.admin_emails,
        admin_subjects: cfg.admin_subjects,
        updated_at: cfg.updated_at,
    }
}

pub async fn get_oidc_config(db: &DatabaseConnection) -> AppResult<AdminOidcConfigResponse> {
    let cfg = oidc_service::get_or_create_oidc_config(db).await?;
    Ok(to_oidc_config_response(cfg))
}

fn validate_http_url(raw: &str, field_name: &str) -> AppResult<()> {
    let parsed = Url::parse(raw)
        .map_err(|_| AppError::Validation(format!("{field_name} 不是有效的 URL")))?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err(AppError::Validation(format!(
            "{field_name} 必须以 http:// 或 https:// 开头"
        )));
    }
    Ok(())
}

pub async fn update_oidc_config(
    db: &DatabaseConnection,
    req: UpdateOidcConfigRequest,
) -> AppResult<AdminOidcConfigResponse> {
    let existing = oidc_service::get_or_create_oidc_config(db).await?;

    let provider_name = req.provider_name.trim().to_string();
    let provider_name = if provider_name.is_empty() {
        "OIDC 单点登录".to_string()
    } else if provider_name.chars().count() > 100 {
        return Err(AppError::Validation("提供商名称不能超过 100 个字符".into()));
    } else {
        provider_name
    };

    let issuer_url = req.issuer_url.trim().trim_end_matches('/').to_string();
    let client_id = req.client_id.trim().to_string();
    let redirect_uri = req.redirect_uri.trim().to_string();
    let scopes = {
        let s = req.scopes.trim();
        if s.is_empty() {
            "openid profile email".to_string()
        } else {
            s.to_string()
        }
    };
    let resource = req.resource.trim().to_string();
    let user_scope = req.user_scope.trim().to_string();
    let admin_scope = req.admin_scope.trim().to_string();

    if !issuer_url.is_empty() {
        validate_http_url(&issuer_url, "Issuer URL")?;
    }
    if !redirect_uri.is_empty() {
        validate_http_url(&redirect_uri, "Redirect URI")?;
    }
    if !resource.is_empty() {
        let parsed = Url::parse(&resource)
            .map_err(|_| AppError::Validation("API Resource Indicator 必须是有效的绝对 URI（如 https://api.example.com）".into()))?;
        if parsed.fragment().is_some() {
            return Err(AppError::Validation("API Resource Indicator 不能包含 # fragment".into()));
        }
    }

    if req.enabled {
        if issuer_url.is_empty() {
            return Err(AppError::Validation("启用 OIDC 时必须填写 Issuer URL".into()));
        }
        if client_id.is_empty() {
            return Err(AppError::Validation("启用 OIDC 时必须填写 Client ID".into()));
        }
        if redirect_uri.is_empty() {
            return Err(AppError::Validation("启用 OIDC 时必须填写 Redirect URI".into()));
        }
    }

    let next_secret = if req.clear_client_secret {
        String::new()
    } else if let Some(secret) = req.client_secret {
        let trimmed = secret.trim();
        if trimmed.is_empty() {
            existing.client_secret.clone()
        } else {
            trimmed.to_string()
        }
    } else {
        existing.client_secret.clone()
    };

    let mut active: oidc_configs::ActiveModel = existing.into();
    active.enabled = Set(req.enabled);
    active.provider_name = Set(provider_name);
    active.issuer_url = Set(issuer_url);
    active.client_id = Set(client_id);
    active.client_secret = Set(next_secret);
    active.redirect_uri = Set(redirect_uri);
    active.scopes = Set(scopes);
    active.resource = Set(resource);
    active.user_scope = Set(user_scope);
    active.admin_scope = Set(admin_scope);
    active.sync_role_on_login = Set(req.sync_role_on_login);
    active.disable_password_login_when_admin_exists =
        Set(req.disable_password_login_when_admin_exists);
    active.auto_promote_first_user = Set(req.auto_promote_first_user);
    active.admin_emails = Set(req.admin_emails.trim().to_string());
    active.admin_subjects = Set(req.admin_subjects.trim().to_string());

    let updated = active.update(db).await?;
    Ok(to_oidc_config_response(updated))
}

pub async fn list_users(
    db: &DatabaseConnection,
    query: AdminUserListQuery,
) -> AppResult<PageData<AdminUserListItem>> {
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query.page_size.unwrap_or(20).clamp(1, 100);

    let mut cond = Condition::all();
    if let Some(role) = query.role {
        cond = cond.add(users::Column::Role.eq(role));
    }
    if let Some(kw) = query.keyword.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let pattern = format!("%{}%", kw);
        cond = cond.add(
            Condition::any()
                .add(Expr::col(users::Column::Username).ilike(pattern.clone()))
                .add(Expr::col(users::Column::Email).ilike(pattern.clone()))
                .add(Expr::col(users::Column::DisplayName).ilike(pattern.clone()))
                .add(Expr::col(users::Column::OidcSub).ilike(pattern)),
        );
    }

    let paginator = users::Entity::find()
        .filter(cond)
        .order_by_desc(users::Column::CreatedAt)
        .paginate(db, page_size);

    let total = paginator.num_items().await?;
    let user_rows = paginator.fetch_page(page - 1).await?;

    let user_ids: Vec<i64> = user_rows.iter().map(|u| u.id).collect();
    if user_ids.is_empty() {
        return Ok(PageData {
            items: vec![],
            total,
            page,
            page_size,
        });
    }

    // Batch-fetch aggregated counts for the page of users
    let sessions = practice_sessions::Entity::find()
        .select_only()
        .column(practice_sessions::Column::UserId)
        .filter(practice_sessions::Column::UserId.is_in(user_ids.clone()))
        .into_tuple::<i64>()
        .all(db)
        .await?;
    let mut session_counts: HashMap<i64, i64> = HashMap::new();
    for uid in sessions {
        *session_counts.entry(uid).or_insert(0) += 1;
    }

    let answers = user_answers::Entity::find()
        .select_only()
        .column(user_answers::Column::UserId)
        .filter(user_answers::Column::UserId.is_in(user_ids.clone()))
        .into_tuple::<i64>()
        .all(db)
        .await?;
    let mut answer_counts: HashMap<i64, i64> = HashMap::new();
    for uid in answers {
        *answer_counts.entry(uid).or_insert(0) += 1;
    }

    let custom_papers = papers::Entity::find()
        .select_only()
        .column(papers::Column::CreatedBy)
        .filter(papers::Column::PaperType.eq(PaperType::Custom))
        .filter(papers::Column::CreatedBy.is_in(user_ids.clone()))
        .into_tuple::<Option<i64>>()
        .all(db)
        .await?;
    let mut custom_paper_counts: HashMap<i64, i64> = HashMap::new();
    for uid in custom_papers.into_iter().flatten() {
        *custom_paper_counts.entry(uid).or_insert(0) += 1;
    }

    let stats_rows = user_question_stats::Entity::find()
        .select_only()
        .column(user_question_stats::Column::UserId)
        .column(user_question_stats::Column::IsInWrongBook)
        .column(user_question_stats::Column::IsBookmarked)
        .filter(user_question_stats::Column::UserId.is_in(user_ids))
        .into_tuple::<(i64, bool, bool)>()
        .all(db)
        .await?;
    let mut wrong_counts: HashMap<i64, i64> = HashMap::new();
    let mut bookmark_counts: HashMap<i64, i64> = HashMap::new();
    for (uid, is_wrong, is_bm) in stats_rows {
        if is_wrong {
            *wrong_counts.entry(uid).or_insert(0) += 1;
        }
        if is_bm {
            *bookmark_counts.entry(uid).or_insert(0) += 1;
        }
    }

    let items = user_rows
        .into_iter()
        .map(|u| AdminUserListItem {
            session_count: *session_counts.get(&u.id).unwrap_or(&0),
            answer_count: *answer_counts.get(&u.id).unwrap_or(&0),
            custom_paper_count: *custom_paper_counts.get(&u.id).unwrap_or(&0),
            wrong_book_count: *wrong_counts.get(&u.id).unwrap_or(&0),
            bookmarked_count: *bookmark_counts.get(&u.id).unwrap_or(&0),
            id: u.id,
            username: u.username,
            display_name: u.display_name,
            email: u.email,
            avatar_url: u.avatar_url,
            role: u.role,
            oidc_issuer: u.oidc_issuer,
            oidc_sub: u.oidc_sub,
            last_login_at: u.last_login_at,
            created_at: u.created_at,
            updated_at: u.updated_at,
        })
        .collect();

    Ok(PageData {
        items,
        total,
        page,
        page_size,
    })
}

pub async fn get_user_detail(
    db: &DatabaseConnection,
    user_id: i64,
) -> AppResult<AdminUserDetailResponse> {
    let user = users::Entity::find_by_id(user_id)
        .one(db)
        .await?
        .ok_or_else(|| AppError::NotFound("用户不存在".into()))?;

    let all_sessions = practice_sessions::Entity::find()
        .filter(practice_sessions::Column::UserId.eq(user_id))
        .order_by_desc(practice_sessions::Column::StartedAt)
        .all(db)
        .await?;

    let total_sessions = all_sessions.len() as i64;
    let submitted_sessions = all_sessions
        .iter()
        .filter(|s| s.status == SessionStatus::Submitted)
        .count() as i64;
    let in_progress_sessions = all_sessions
        .iter()
        .filter(|s| s.status == SessionStatus::InProgress)
        .count() as i64;
    let total_elapsed_sec: i64 = all_sessions.iter().map(|s| s.elapsed_sec as i64).sum();

    let scaled_scores: Vec<f64> = all_sessions
        .iter()
        .filter(|s| s.status == SessionStatus::Submitted)
        .filter_map(|s| s.scaled_score.and_then(|d| d.to_f64()))
        .collect();
    let average_scaled_score = if scaled_scores.is_empty() {
        None
    } else {
        Some((scaled_scores.iter().sum::<f64>() / scaled_scores.len() as f64 * 10.0).round() / 10.0)
    };
    let best_scaled_score = scaled_scores
        .iter()
        .copied()
        .reduce(f64::max);

    let all_answers = user_answers::Entity::find()
        .select_only()
        .column(user_answers::Column::IsCorrect)
        .filter(user_answers::Column::UserId.eq(user_id))
        .into_tuple::<Option<bool>>()
        .all(db)
        .await?;
    let total_answers = all_answers.len() as i64;
    let graded_answers: Vec<bool> = all_answers.into_iter().flatten().collect();
    let correct_answers = graded_answers.iter().filter(|&&c| c).count() as i64;
    let overall_accuracy = if graded_answers.is_empty() {
        0.0
    } else {
        ((correct_answers as f64 / graded_answers.len() as f64) * 1000.0).round() / 10.0
    };

    let stats_rows = user_question_stats::Entity::find()
        .select_only()
        .column(user_question_stats::Column::IsInWrongBook)
        .column(user_question_stats::Column::IsBookmarked)
        .filter(user_question_stats::Column::UserId.eq(user_id))
        .into_tuple::<(bool, bool)>()
        .all(db)
        .await?;
    let wrong_book_count = stats_rows.iter().filter(|(w, _)| *w).count() as i64;
    let bookmarked_count = stats_rows.iter().filter(|(_, b)| *b).count() as i64;

    let custom_paper_models = papers::Entity::find()
        .filter(papers::Column::PaperType.eq(PaperType::Custom))
        .filter(papers::Column::CreatedBy.eq(user_id))
        .order_by_desc(papers::Column::CreatedAt)
        .all(db)
        .await?;
    let custom_paper_count = custom_paper_models.len() as i64;

    // Resolve paper titles for recent 20 sessions
    let recent_slice: Vec<practice_sessions::Model> = all_sessions.into_iter().take(20).collect();
    let paper_ids: Vec<i64> = recent_slice.iter().filter_map(|s| s.paper_id).collect();
    let paper_titles: HashMap<i64, String> = if paper_ids.is_empty() {
        HashMap::new()
    } else {
        papers::Entity::find()
            .select_only()
            .column(papers::Column::Id)
            .column(papers::Column::Title)
            .filter(papers::Column::Id.is_in(paper_ids))
            .into_tuple::<(i64, String)>()
            .all(db)
            .await?
            .into_iter()
            .collect()
    };

    let recent_sessions = recent_slice
        .into_iter()
        .map(|s| AdminUserSessionItem {
            paper_title: s.paper_id.and_then(|pid| paper_titles.get(&pid).cloned()),
            id: s.id,
            mode: s.mode,
            exam_type: s.exam_type,
            paper_id: s.paper_id,
            status: s.status,
            total_questions: s.total_questions,
            correct_count: s.correct_count,
            scaled_score: s.scaled_score.and_then(|d| d.to_f64()),
            elapsed_sec: s.elapsed_sec,
            started_at: s.started_at,
            submitted_at: s.submitted_at,
        })
        .collect();

    let custom_papers = custom_paper_models
        .into_iter()
        .map(|p| AdminUserCustomPaperItem {
            id: p.id,
            exam_type: p.exam_type,
            title: p.title,
            is_public: p.is_public,
            time_limit_sec: p.time_limit_sec,
            created_at: p.created_at,
        })
        .collect();

    Ok(AdminUserDetailResponse {
        id: user.id,
        username: user.username,
        display_name: user.display_name,
        email: user.email,
        avatar_url: user.avatar_url,
        role: user.role,
        oidc_issuer: user.oidc_issuer,
        oidc_sub: user.oidc_sub,
        last_login_at: user.last_login_at,
        created_at: user.created_at,
        updated_at: user.updated_at,
        stats: AdminUserStats {
            total_sessions,
            submitted_sessions,
            in_progress_sessions,
            total_answers,
            correct_answers,
            overall_accuracy,
            average_scaled_score,
            best_scaled_score,
            total_elapsed_sec,
            wrong_book_count,
            bookmarked_count,
            custom_paper_count,
        },
        recent_sessions,
        custom_papers,
    })
}

pub async fn is_role_managed_by_oidc(db: &DatabaseConnection) -> AppResult<bool> {
    let cfg = oidc_service::get_or_create_oidc_config(db).await?;
    let has_rules = !cfg.admin_scope.trim().is_empty()
        || !cfg.admin_emails.trim().is_empty()
        || !cfg.admin_subjects.trim().is_empty();
    Ok(cfg.sync_role_on_login && has_rules)
}

pub async fn update_user_role(
    db: &DatabaseConnection,
    admin: &AdminUser,
    user_id: i64,
    req: UpdateUserRoleRequest,
) -> AppResult<users::Model> {
    if is_role_managed_by_oidc(db).await? {
        return Err(AppError::BadRequest(
            "当前已开启 OIDC 角色自动同步，请在身份提供商中调整用户权限".into(),
        ));
    }

    if !admin.is_bootstrap_admin && admin.user_id == user_id && req.role != UserRole::Admin {
        return Err(AppError::BadRequest("不能取消当前登录管理员自己的管理员权限".into()));
    }

    let user = users::Entity::find_by_id(user_id)
        .one(db)
        .await?
        .ok_or_else(|| AppError::NotFound("用户不存在".into()))?;

    let mut active: users::ActiveModel = user.into();
    active.role = Set(req.role);
    let updated = active.update(db).await?;
    Ok(updated)
}

pub async fn clear_user_data(
    db: &DatabaseConnection,
    user_id: i64,
) -> AppResult<ClearUserDataResponse> {
    let exists = users::Entity::find_by_id(user_id).one(db).await?;
    if exists.is_none() {
        return Err(AppError::NotFound("用户不存在".into()));
    }

    let txn = db.begin().await?;

    let stats_res = user_question_stats::Entity::delete_many()
        .filter(user_question_stats::Column::UserId.eq(user_id))
        .exec(&txn)
        .await?;

    let answers_res = user_answers::Entity::delete_many()
        .filter(user_answers::Column::UserId.eq(user_id))
        .exec(&txn)
        .await?;

    let sessions_res = practice_sessions::Entity::delete_many()
        .filter(practice_sessions::Column::UserId.eq(user_id))
        .exec(&txn)
        .await?;

    let papers_res = papers::Entity::delete_many()
        .filter(papers::Column::CreatedBy.eq(user_id))
        .filter(papers::Column::PaperType.eq(PaperType::Custom))
        .exec(&txn)
        .await?;

    txn.commit().await?;

    tracing::info!(
        user_id,
        sessions_deleted = sessions_res.rows_affected,
        answers_deleted = answers_res.rows_affected,
        stats_deleted = stats_res.rows_affected,
        custom_papers_deleted = papers_res.rows_affected,
        "Admin cleared user data"
    );

    Ok(ClearUserDataResponse {
        sessions_deleted: sessions_res.rows_affected,
        answers_deleted: answers_res.rows_affected,
        stats_deleted: stats_res.rows_affected,
        custom_papers_deleted: papers_res.rows_affected,
    })
}

pub async fn delete_user(
    db: &DatabaseConnection,
    admin: &AdminUser,
    user_id: i64,
) -> AppResult<()> {
    if !admin.is_bootstrap_admin && admin.user_id == user_id {
        return Err(AppError::BadRequest("不能删除当前登录的管理员账号".into()));
    }

    let user = users::Entity::find_by_id(user_id)
        .one(db)
        .await?
        .ok_or_else(|| AppError::NotFound("用户不存在".into()))?;

    let txn = db.begin().await?;

    // Delete custom papers owned by this user first
    papers::Entity::delete_many()
        .filter(papers::Column::CreatedBy.eq(user_id))
        .filter(papers::Column::PaperType.eq(PaperType::Custom))
        .exec(&txn)
        .await?;

    // Deleting the user cascades practice_sessions, practice_session_items, user_answers, user_question_stats
    users::Entity::delete_by_id(user.id).exec(&txn).await?;

    txn.commit().await?;

    tracing::info!(user_id, username = %user.username, "Admin deleted user");
    Ok(())
}
