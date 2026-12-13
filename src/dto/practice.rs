use crate::entities::sea_orm_active_enums::{
    ExamType, GroupType, PracticeMode, QuestionType, SessionItemStatus, SessionStatus,
};
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct CreateSessionRequest {
    pub mode: PracticeMode,
    pub exam_type: Option<ExamType>,
    pub paper_id: Option<i64>,
    pub group_ids: Option<Vec<i64>>,
    #[serde(default)]
    pub is_timed: bool,
}

#[derive(Debug, Deserialize)]
pub struct ListSessionsQuery {
    pub mode: Option<PracticeMode>,
    pub exam_type: Option<ExamType>,
    pub status: Option<SessionStatus>,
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
pub struct SessionSummaryDto {
    pub id: i64,
    pub mode: PracticeMode,
    pub exam_type: ExamType,
    pub paper_id: Option<i64>,
    pub paper_title: Option<String>,
    pub status: SessionStatus,
    pub is_timed: bool,
    pub elapsed_sec: i32,
    pub total_questions: i16,
    pub correct_count: i16,
    pub objective_score: Option<f64>,
    pub scaled_score: Option<f64>,
    pub started_at: DateTime<FixedOffset>,
    pub submitted_at: Option<DateTime<FixedOffset>>,
}

#[derive(Debug, Serialize)]
pub struct PracticeQuestionDto {
    pub id: i64,
    pub group_id: i64,
    pub order_in_group: i16,
    pub display_no: Option<i16>,
    pub default_no: Option<i16>,
    pub question_type: QuestionType,
    pub stem: String,
    pub options: Option<serde_json::Value>,
    pub audio_start_sec: Option<f64>,
    pub audio_end_sec: Option<f64>,
    pub weight: f64,
    pub user_answer_id: Option<i64>,
    pub user_answer: Option<String>,
    // Only populated after submission:
    pub correct_answer: Option<String>,
    pub reference_answer: Option<String>,
    pub explanation: Option<String>,
    pub is_correct: Option<bool>,
    pub score: Option<f64>,
    pub ai_feedback: Option<serde_json::Value>,
    // User question stats metadata:
    pub is_in_wrong_book: bool,
    pub is_bookmarked: bool,
    pub user_note: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct PracticeSessionItemDto {
    pub item_id: i64,
    pub group_id: i64,
    pub section_key: String,
    pub sort_order: i16,
    pub start_no: Option<i16>,
    pub elapsed_sec: i32,
    pub status: SessionItemStatus,
    pub exam_type: ExamType,
    pub group_type: GroupType,
    pub sub_category: Option<String>,
    pub directions: Option<String>,
    pub intro: Option<String>,
    pub title: Option<String>,
    pub content: serde_json::Value,
    pub audio_asset_id: Option<i64>,
    pub audio_url: Option<String>,
    pub audio_duration_sec: Option<f64>,
    pub audio_start_sec: Option<f64>,
    pub audio_end_sec: Option<f64>,
    pub source_year: Option<i16>,
    pub source_month: Option<i16>,
    pub questions: Vec<PracticeQuestionDto>,
}

#[derive(Debug, Serialize)]
pub struct SessionDetailDto {
    pub id: i64,
    pub mode: PracticeMode,
    pub exam_type: ExamType,
    pub paper_id: Option<i64>,
    pub paper_title: Option<String>,
    pub status: SessionStatus,
    pub is_timed: bool,
    pub time_limit_sec: Option<i32>,
    pub elapsed_sec: i32,
    pub total_questions: i16,
    pub correct_count: i16,
    pub objective_score: Option<f64>,
    pub scaled_score: Option<f64>,
    pub section_scores: Option<serde_json::Value>,
    pub started_at: DateTime<FixedOffset>,
    pub submitted_at: Option<DateTime<FixedOffset>>,
    pub items: Vec<PracticeSessionItemDto>,
}

#[derive(Debug, Deserialize)]
pub struct SaveAnswerEntry {
    pub question_id: i64,
    pub answer_text: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SaveItemProgressEntry {
    pub item_id: i64,
    pub elapsed_sec: Option<i32>,
    pub status: Option<SessionItemStatus>,
}

#[derive(Debug, Deserialize)]
pub struct SaveAnswersRequest {
    pub elapsed_sec: Option<i32>,
    #[serde(default)]
    pub answers: Vec<SaveAnswerEntry>,
    #[serde(default)]
    pub items: Vec<SaveItemProgressEntry>,
}

#[derive(Debug, Deserialize)]
pub struct SubmitSessionRequest {
    pub elapsed_sec: Option<i32>,
    #[serde(default)]
    pub answers: Vec<SaveAnswerEntry>,
}

#[derive(Debug, Deserialize)]
pub struct SubmitItemRequest {
    pub elapsed_sec: Option<i32>,
    #[serde(default)]
    pub answers: Vec<SaveAnswerEntry>,
}

#[derive(Debug, Deserialize)]
pub struct SelfGradeRequest {
    pub score: f64,
    pub comment: Option<String>,
}
