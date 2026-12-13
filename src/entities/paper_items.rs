use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "paper_items")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub paper_id: i64,
    pub group_id: i64,
    pub section_key: String,
    pub sort_order: i16,
    pub start_no: Option<i16>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::papers::Entity",
        from = "Column::PaperId",
        to = "super::papers::Column::Id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    Papers,
    #[sea_orm(
        belongs_to = "super::question_groups::Entity",
        from = "Column::GroupId",
        to = "super::question_groups::Column::Id",
        on_update = "NoAction",
        on_delete = "Restrict"
    )]
    QuestionGroups,
}

impl Related<super::papers::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Papers.def()
    }
}

impl Related<super::question_groups::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::QuestionGroups.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
