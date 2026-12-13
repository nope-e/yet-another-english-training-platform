use crate::dto::practice::PracticeSessionItemDto;
use crate::entities::sea_orm_active_enums::{ExamType, GroupType, PaperType};
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct ListPapersQuery {
    pub paper_type: Option<PaperType>,
    pub exam_type: Option<ExamType>,
    pub year: Option<i16>,
    pub keyword: Option<String>,
    #[serde(default)]
    pub only_mine: bool,
    #[serde(default = "default_page")]
    pub page: u64,
    #[serde(default = "default_page_size")]
    pub page_size: u64,
}

fn default_page() -> u64 {
    1
}
fn default_page_size() -> u64 {
    24
}

#[derive(Debug, Serialize)]
pub struct PaperSummaryDto {
    pub id: i64,
    pub paper_type: PaperType,
    pub exam_type: ExamType,
    pub title: String,
    pub year: Option<i16>,
    pub month: Option<i16>,
    pub set_number: Option<i16>,
    pub created_by: Option<i64>,
    pub is_public: bool,
    pub time_limit_sec: Option<i32>,
    pub question_count: i64,
    pub group_count: i64,
    pub attempt_count: i64,
    pub best_scaled_score: Option<f64>,
    pub last_session_id: Option<i64>,
    pub last_session_status: Option<String>,
    pub created_at: DateTime<FixedOffset>,
}

#[derive(Debug, Serialize)]
pub struct PaperItemDetailDto {
    pub id: i64,
    pub group_id: i64,
    pub section_key: String,
    pub sort_order: i16,
    pub start_no: Option<i16>,
    pub group_type: GroupType,
    pub sub_category: Option<String>,
    pub title: Option<String>,
    pub intro: Option<String>,
    pub question_count: i16,
    pub source_year: Option<i16>,
    pub source_month: Option<i16>,
}

#[derive(Debug, Serialize)]
pub struct PaperDetailDto {
    pub id: i64,
    pub paper_type: PaperType,
    pub exam_type: ExamType,
    pub title: String,
    pub year: Option<i16>,
    pub month: Option<i16>,
    pub set_number: Option<i16>,
    pub created_by: Option<i64>,
    pub is_public: bool,
    pub time_limit_sec: Option<i32>,
    pub metadata: serde_json::Value,
    pub items: Vec<PaperItemDetailDto>,
}

#[derive(Debug, Serialize)]
pub struct PaperPreviewDto {
    pub id: i64,
    pub paper_type: PaperType,
    pub exam_type: ExamType,
    pub title: String,
    pub year: Option<i16>,
    pub month: Option<i16>,
    pub set_number: Option<i16>,
    pub created_by: Option<i64>,
    pub is_public: bool,
    pub time_limit_sec: Option<i32>,
    pub total_questions: i16,
    pub items: Vec<PracticeSessionItemDto>,
}

#[derive(Debug, Deserialize)]
pub struct CustomPaperItemInput {
    pub group_id: i64,
    pub section_key: Option<String>,
    pub sort_order: Option<i16>,
}

#[derive(Debug, Deserialize)]
pub struct SaveCustomPaperRequest {
    pub title: String,
    pub exam_type: ExamType,
    pub time_limit_sec: Option<i32>,
    #[serde(default)]
    pub is_public: bool,
    pub items: Vec<CustomPaperItemInput>,
}

#[derive(Debug, Deserialize)]
pub struct AutoGenerateQuota {
    #[serde(default)]
    pub writing: usize,
    #[serde(default)]
    pub listening_a: usize,
    #[serde(default)]
    pub listening_b: usize,
    #[serde(default)]
    pub listening_c: usize,
    #[serde(default)]
    pub banked_cloze: usize,
    #[serde(default)]
    pub long_reading: usize,
    #[serde(default)]
    pub careful_reading: usize,
    #[serde(default)]
    pub translation: usize,
}

#[derive(Debug, Deserialize)]
pub struct GenerateCustomPaperRequest {
    pub title: Option<String>,
    pub exam_type: ExamType,
    /// standard_cet | reading_focus | listening_focus | custom_quota
    pub template: String,
    pub time_limit_sec: Option<i32>,
    pub year_from: Option<i16>,
    pub year_to: Option<i16>,
    #[serde(default)]
    pub exclude_done: bool,
    pub quota: Option<AutoGenerateQuota>,
}
