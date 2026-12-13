use super::sea_orm_active_enums::QuestionType;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "questions")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub group_id: i64,
    pub order_in_group: i16,
    pub default_no: Option<i16>,
    pub question_type: QuestionType,
    #[sea_orm(column_type = "Text")]
    pub stem: String,
    #[sea_orm(column_type = "JsonBinary", nullable)]
    pub options: Option<Json>,
    pub correct_answer: Option<String>,
    #[sea_orm(column_type = "Text", nullable)]
    pub reference_answer: Option<String>,
    #[sea_orm(column_type = "Text", nullable)]
    pub explanation: Option<String>,
    #[sea_orm(column_type = "Double", nullable)]
    pub audio_start_sec: Option<f64>,
    #[sea_orm(column_type = "Double", nullable)]
    pub audio_end_sec: Option<f64>,
    #[sea_orm(column_type = "Decimal(Some((5, 2)))")]
    pub weight: Decimal,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::question_groups::Entity",
        from = "Column::GroupId",
        to = "super::question_groups::Column::Id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    QuestionGroups,
    #[sea_orm(has_many = "super::user_answers::Entity")]
    UserAnswers,
    #[sea_orm(has_many = "super::user_question_stats::Entity")]
    UserQuestionStats,
}

impl Related<super::question_groups::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::QuestionGroups.def()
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
