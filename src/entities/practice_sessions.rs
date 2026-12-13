use super::sea_orm_active_enums::{ExamType, PracticeMode, SessionStatus};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "practice_sessions")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub user_id: i64,
    pub mode: PracticeMode,
    pub exam_type: ExamType,
    pub paper_id: Option<i64>,
    pub status: SessionStatus,
    pub is_timed: bool,
    pub elapsed_sec: i32,
    pub total_questions: i16,
    pub correct_count: i16,
    #[sea_orm(column_type = "Decimal(Some((6, 2)))", nullable)]
    pub objective_score: Option<Decimal>,
    #[sea_orm(column_type = "Decimal(Some((5, 1)))", nullable)]
    pub scaled_score: Option<Decimal>,
    #[sea_orm(column_type = "JsonBinary", nullable)]
    pub section_scores: Option<Json>,
    pub started_at: DateTimeWithTimeZone,
    pub submitted_at: Option<DateTimeWithTimeZone>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::users::Entity",
        from = "Column::UserId",
        to = "super::users::Column::Id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    Users,
    #[sea_orm(
        belongs_to = "super::papers::Entity",
        from = "Column::PaperId",
        to = "super::papers::Column::Id",
        on_update = "NoAction",
        on_delete = "SetNull"
    )]
    Papers,
    #[sea_orm(has_many = "super::practice_session_items::Entity")]
    PracticeSessionItems,
    #[sea_orm(has_many = "super::user_answers::Entity")]
    UserAnswers,
}

impl Related<super::users::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Users.def()
    }
}

impl Related<super::papers::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Papers.def()
    }
}

impl Related<super::practice_session_items::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::PracticeSessionItems.def()
    }
}

impl Related<super::user_answers::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::UserAnswers.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
