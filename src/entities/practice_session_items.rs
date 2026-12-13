use super::sea_orm_active_enums::SessionItemStatus;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "practice_session_items")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub session_id: i64,
    pub group_id: i64,
    pub section_key: Option<String>,
    pub sort_order: i16,
    pub elapsed_sec: i32,
    pub status: SessionItemStatus,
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
        belongs_to = "super::question_groups::Entity",
        from = "Column::GroupId",
        to = "super::question_groups::Column::Id",
        on_update = "NoAction",
        on_delete = "Restrict"
    )]
    QuestionGroups,
}

impl Related<super::practice_sessions::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::PracticeSessions.def()
    }
}

impl Related<super::question_groups::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::QuestionGroups.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
