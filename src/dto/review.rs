use crate::entities::sea_orm_active_enums::{ExamType, GroupType, QuestionType};
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct ReviewListQuery {
    /// wrong | bookmarked | all
    pub tab: Option<String>,
    pub exam_type: Option<ExamType>,
    pub group_type: Option<GroupType>,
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
pub struct ReviewQuestionDto {
    pub question_id: i64,
    pub group_id: i64,
    pub exam_type: ExamType,
    pub group_type: GroupType,
    pub sub_category: Option<String>,
    pub group_title: Option<String>,
    pub source_year: Option<i16>,
    pub source_month: Option<i16>,
    pub default_no: Option<i16>,
    pub question_type: QuestionType,
    pub stem: String,
    pub options: Option<serde_json::Value>,
    pub correct_answer: Option<String>,
    pub attempt_count: i32,
    pub wrong_count: i32,
    pub last_is_correct: Option<bool>,
    pub last_answered_at: Option<DateTime<FixedOffset>>,
    pub is_in_wrong_book: bool,
    pub is_bookmarked: bool,
    pub user_note: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateReviewQuestionRequest {
    pub is_in_wrong_book: Option<bool>,
    pub is_bookmarked: Option<bool>,
    pub user_note: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct WrongDrillRequest {
    pub exam_type: Option<ExamType>,
    pub group_type: Option<GroupType>,
    pub group_ids: Option<Vec<i64>>,
    #[serde(default = "default_limit")]
    pub limit: usize,
}

fn default_limit() -> usize {
    5
}
