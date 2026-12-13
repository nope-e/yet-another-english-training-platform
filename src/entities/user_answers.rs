use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "user_answers")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub session_id: i64,
    pub user_id: i64,
    pub group_id: i64,
    pub question_id: i64,
    #[sea_orm(column_type = "Text", nullable)]
    pub answer_text: Option<String>,
    pub is_correct: Option<bool>,
    #[sea_orm(column_type = "Decimal(Some((6, 2)))", nullable)]
    pub score: Option<Decimal>,
    #[sea_orm(column_type = "JsonBinary", nullable)]
    pub ai_feedback: Option<Json>,
    pub answered_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::practice_sessions::Entity",
        from = "Column::SessionId",
        to = "super::practice_sessions::Column::Id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    PracticeSessions,
    #[sea_orm(
        belongs_to = "super::users::Entity",
        from = "Column::UserId",
        to = "super::users::Column::Id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    Users,
    #[sea_orm(
        belongs_to = "super::question_groups::Entity",
        from = "Column::GroupId",
        to = "super::question_groups::Column::Id",
        on_update = "NoAction",
        on_delete = "Restrict"
    )]
    QuestionGroups,
    #[sea_orm(
        belongs_to = "super::questions::Entity",
        from = "Column::QuestionId",
        to = "super::questions::Column::Id",
        on_update = "NoAction",
        on_delete = "Restrict"
    )]
    Questions,
}

impl Related<super::practice_sessions::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::PracticeSessions.def()
    }
}

impl Related<super::users::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Users.def()
    }
}

impl Related<super::question_groups::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::QuestionGroups.def()
    }
}

impl Related<super::questions::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Questions.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
