use crate::entities::sea_orm_active_enums::{ExamType, GroupType};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct ListGroupsQuery {
    pub exam_type: Option<ExamType>,
    pub group_type: Option<GroupType>,
    pub sub_category: Option<String>,
    pub year_from: Option<i16>,
    pub year_to: Option<i16>,
    pub keyword: Option<String>,
    /// all | undone | done | wrong | bookmarked
    pub drill_filter: Option<String>,
    #[serde(default = "default_page")]
    pub page: u64,
    #[serde(default = "default_page_size")]
    pub page_size: u64,
}

fn default_page() -> u64 {
    1
}
fn default_page_size() -> u64 {
    20
}

#[derive(Debug, Serialize)]
pub struct GroupListItemDto {
    pub id: i64,
    pub exam_type: ExamType,
    pub group_type: GroupType,
    pub sub_category: Option<String>,
    pub title: Option<String>,
    pub intro: Option<String>,
    pub question_count: i16,
    pub source_year: Option<i16>,
    pub source_month: Option<i16>,
    pub has_audio: bool,
    pub audio_duration_sec: Option<f64>,
    pub attempt_count: i64,
    pub wrong_count: i64,
    pub has_bookmarked: bool,
}

#[derive(Debug, Serialize)]
pub struct FacetCount {
    pub value: String,
    pub count: i64,
}

#[derive(Debug, Serialize)]
pub struct GroupFacetsDto {
    pub years: Vec<i16>,
    pub group_types: Vec<FacetCount>,
    pub sub_categories: Vec<FacetCount>,
}
