use super::sea_orm_active_enums::ExamType;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "audio_assets")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub exam_type: ExamType,
    #[sea_orm(unique)]
    pub source_key: String,
    #[sea_orm(unique)]
    pub content_hash: Option<String>,
    #[sea_orm(column_type = "Text")]
    pub storage_path: String,
    #[sea_orm(column_type = "Double")]
    pub duration_sec: f64,
    pub file_size: i64,
    pub created_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::question_groups::Entity")]
    QuestionGroups,
}

impl Related<super::question_groups::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::QuestionGroups.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
