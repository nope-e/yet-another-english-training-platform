use super::sea_orm_active_enums::UserRole;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "users")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    #[sea_orm(unique)]
    pub username: String,
    #[sea_orm(unique)]
    pub email: Option<String>,
    pub role: UserRole,
    #[sea_orm(column_type = "Text", nullable)]
    pub oidc_issuer: Option<String>,
    pub oidc_sub: Option<String>,
    pub display_name: Option<String>,
    #[sea_orm(column_type = "Text", nullable)]
    pub avatar_url: Option<String>,
    pub last_login_at: Option<DateTimeWithTimeZone>,
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::papers::Entity")]
    Papers,
    #[sea_orm(has_many = "super::practice_sessions::Entity")]
    PracticeSessions,
    #[sea_orm(has_many = "super::user_answers::Entity")]
    UserAnswers,
    #[sea_orm(has_many = "super::user_question_stats::Entity")]
    UserQuestionStats,
}

impl Related<super::papers::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Papers.def()
    }
}

impl Related<super::practice_sessions::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::PracticeSessions.def()
    }
}

impl Related<super::user_answers::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::UserAnswers.def()
    }
}

impl Related<super::user_question_stats::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::UserQuestionStats.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
