use super::sea_orm_active_enums::{ExamType, PaperType};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "papers")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub paper_type: PaperType,
    pub exam_type: ExamType,
    pub title: String,
    #[sea_orm(unique)]
    pub source_uuid: Option<Uuid>,
    pub year: Option<i16>,
    pub month: Option<i16>,
    pub set_number: Option<i16>,
    pub created_by: Option<i64>,
    pub is_public: bool,
    pub time_limit_sec: Option<i32>,
    #[sea_orm(column_type = "JsonBinary")]
    pub metadata: Json,
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::users::Entity",
        from = "Column::CreatedBy",
        to = "super::users::Column::Id",
        on_update = "NoAction",
        on_delete = "SetNull"
    )]
    Users,
    #[sea_orm(has_many = "super::paper_items::Entity")]
    PaperItems,
    #[sea_orm(has_many = "super::practice_sessions::Entity")]
    PracticeSessions,
}

impl Related<super::users::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Users.def()
    }
}

impl Related<super::paper_items::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::PaperItems.def()
    }
}

impl Related<super::practice_sessions::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::PracticeSessions.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
