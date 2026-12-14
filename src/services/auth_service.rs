use crate::dto::auth::UserProfile;
use crate::entities::users;
use crate::error::{AppError, AppResult};
use sea_orm::{DatabaseConnection, EntityTrait};

pub fn to_profile(m: users::Model) -> UserProfile {
    UserProfile {
        id: m.id,
        username: m.username,
        display_name: m.display_name,
        email: m.email,
        avatar_url: m.avatar_url,
        role: m.role,
        oidc_issuer: m.oidc_issuer,
        oidc_sub: m.oidc_sub,
        last_login_at: m.last_login_at,
        created_at: m.created_at,
    }
}

pub async fn get_me(db: &DatabaseConnection, user_id: i64) -> AppResult<UserProfile> {
    let user = users::Entity::find_by_id(user_id)
        .one(db)
        .await?
        .ok_or_else(|| AppError::NotFound("用户不存在".into()))?;
    Ok(to_profile(user))
}
