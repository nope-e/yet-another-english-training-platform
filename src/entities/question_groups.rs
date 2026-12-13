use super::sea_orm_active_enums::{ExamType, GroupType};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "question_groups")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub exam_type: ExamType,
    pub group_type: GroupType,
    pub sub_category: Option<String>,
    #[sea_orm(unique)]
    pub content_hash: String,
    #[sea_orm(column_type = "Text", nullable)]
    pub directions: Option<String>,
    #[sea_orm(column_type = "Text", nullable)]
    pub intro: Option<String>,
    #[sea_orm(column_type = "Text", nullable)]
    pub title: Option<String>,
    #[sea_orm(column_type = "JsonBinary")]
    pub content: Json,
    pub audio_asset_id: Option<i64>,
    #[sea_orm(column_type = "Double", nullable)]
    pub audio_start_sec: Option<f64>,
    #[sea_orm(column_type = "Double", nullable)]
    pub audio_end_sec: Option<f64>,
    pub question_count: i16,
    pub difficulty: Option<i16>,
    pub source_year: Option<i16>,
    pub source_month: Option<i16>,
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::audio_assets::Entity",
        from = "Column::AudioAssetId",
        to = "super::audio_assets::Column::Id",
        on_update = "NoAction",
        on_delete = "Restrict"
    )]
    AudioAssets,
    #[sea_orm(has_many = "super::questions::Entity")]
    Questions,
    #[sea_orm(has_many = "super::paper_items::Entity")]
    PaperItems,
    #[sea_orm(has_many = "super::practice_session_items::Entity")]
    PracticeSessionItems,
    #[sea_orm(has_many = "super::question_group_tags::Entity")]
    QuestionGroupTags,
}

impl Related<super::audio_assets::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::AudioAssets.def()
    }
}

impl Related<super::questions::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Questions.def()
    }
}

impl Related<super::paper_items::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::PaperItems.def()
    }
}

impl Related<super::practice_session_items::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::PracticeSessionItems.def()
    }
}

impl Related<super::tags::Entity> for Entity {
    fn to() -> RelationDef {
        super::question_group_tags::Relation::Tags.def()
    }
    fn via() -> Option<RelationDef> {
        Some(super::question_group_tags::Relation::QuestionGroups.def().rev())
    }
}

impl ActiveModelBehavior for ActiveModel {}
