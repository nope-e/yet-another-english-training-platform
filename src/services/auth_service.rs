use crate::auth::{jwt, password};
use crate::config::AppConfig;
use crate::dto::auth::{AuthResponse, LoginRequest, RegisterRequest, UserProfile};
use crate::entities::sea_orm_active_enums::UserRole;
use crate::entities::users;
use crate::error::{AppError, AppResult};
use anyhow::Context;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, DatabaseConnection, EntityTrait, QueryFilter, Set,
};

fn to_profile(m: users::Model) -> UserProfile {
    UserProfile {
        id: m.id,
        username: m.username,
        email: m.email,
        role: m.role,
        created_at: m.created_at,
    }
}

pub async fn register(
    db: &DatabaseConnection,
    config: &AppConfig,
    req: RegisterRequest,
) -> AppResult<AuthResponse> {
    let username = req.username.trim().to_string();
    if username.len() < 2 || username.len() > 32 {
        return Err(AppError::Validation("用户名长度需在 2 到 32 个字符之间".into()));
    }
    if req.password.len() < 6 || req.password.len() > 72 {
        return Err(AppError::Validation("密码长度需在 6 到 72 个字符之间".into()));
    }
    let email = req
        .email
        .map(|e| e.trim().to_lowercase())
        .filter(|e| !e.is_empty());
    if let Some(ref em) = email
        && (!em.contains('@') || em.len() > 255)
    {
        return Err(AppError::Validation("邮箱格式不正确".into()));
    }

    let existing = users::Entity::find()
        .filter(users::Column::Username.eq(&username))
        .one(db)
        .await?;
    if existing.is_some() {
        return Err(AppError::Conflict("该用户名已被注册".into()));
    }

    if let Some(ref em) = email {
        let email_exists = users::Entity::find()
            .filter(users::Column::Email.eq(em))
            .one(db)
            .await?;
        if email_exists.is_some() {
            return Err(AppError::Conflict("该邮箱已被注册".into()));
        }
    }

    let hash = password::hash_password(&req.password)
        .context("Password hashing failed during registration")?;

    let active = users::ActiveModel {
        username: Set(username),
        email: Set(email),
        password_hash: Set(hash),
        role: Set(UserRole::User),
        ..Default::default()
    };
    let created = active.insert(db).await?;

    let token = jwt::issue_token(
        created.id,
        &created.username,
        created.role.clone(),
        &config.jwt_secret,
        config.jwt_expire_hours,
    )
    .context("Failed to issue JWT for newly registered user")?;

    Ok(AuthResponse {
        token,
        user: to_profile(created),
    })
}

pub async fn login(
    db: &DatabaseConnection,
    config: &AppConfig,
    req: LoginRequest,
) -> AppResult<AuthResponse> {
    let identifier = req.identifier.trim().to_string();
    if identifier.is_empty() || req.password.is_empty() {
        return Err(AppError::Validation("请输入用户名/邮箱和密码".into()));
    }

    let user = users::Entity::find()
        .filter(
            Condition::any()
                .add(users::Column::Username.eq(&identifier))
                .add(users::Column::Email.eq(identifier.to_lowercase())),
        )
        .one(db)
        .await?
        .ok_or_else(|| AppError::Unauthorized("用户名或密码错误".into()))?;

    let valid = password::verify_password(&req.password, &user.password_hash)
        .context("Password verification error")?;
    if !valid {
        return Err(AppError::Unauthorized("用户名或密码错误".into()));
    }

    let token = jwt::issue_token(
        user.id,
        &user.username,
        user.role.clone(),
        &config.jwt_secret,
        config.jwt_expire_hours,
    )
    .context("Failed to issue JWT on login")?;

    Ok(AuthResponse {
        token,
        user: to_profile(user),
    })
}

pub async fn get_me(db: &DatabaseConnection, user_id: i64) -> AppResult<UserProfile> {
    let user = users::Entity::find_by_id(user_id)
        .one(db)
        .await?
        .ok_or_else(|| AppError::NotFound("用户不存在".into()))?;
    Ok(to_profile(user))
}

pub async fn ensure_demo_user(db: &DatabaseConnection) -> anyhow::Result<()> {
    let existing = users::Entity::find()
        .filter(users::Column::Username.eq("demo"))
        .one(db)
        .await
        .context("Failed querying demo user")?;
    if existing.is_some() {
        return Ok(());
    }

    let hash = password::hash_password("demo123456").context("Failed hashing demo password")?;
    let active = users::ActiveModel {
        username: Set("demo".to_string()),
        email: Set(Some("demo@cet-platform.local".to_string())),
        password_hash: Set(hash),
        role: Set(UserRole::User),
        ..Default::default()
    };
    active
        .insert(db)
        .await
        .context("Failed inserting demo seed user")?;
    tracing::info!("Seeded demo user: demo / demo123456");
    Ok(())
}
