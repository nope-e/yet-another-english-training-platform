use crate::entities::sea_orm_active_enums::{ExamType, GroupType, PracticeMode};
use chrono::{DateTime, FixedOffset};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct AnalyticsOverviewDto {
    pub total_sessions: i64,
    pub submitted_sessions: i64,
    pub total_questions_answered: i64,
    pub overall_accuracy: f64,
    pub average_scaled_score: Option<f64>,
    pub best_scaled_score: Option<f64>,
    pub total_elapsed_sec: i64,
    pub wrong_book_count: i64,
    pub bookmarked_count: i64,
}

#[derive(Debug, Serialize)]
pub struct ScoreTrendPointDto {
    pub session_id: i64,
    pub exam_type: ExamType,
    pub mode: PracticeMode,
    pub title: String,
    pub scaled_score: f64,
    pub accuracy: f64,
    pub submitted_at: DateTime<FixedOffset>,
}

#[derive(Debug, Serialize)]
pub struct WeaknessItemDto {
    pub group_type: GroupType,
    pub sub_category: Option<String>,
    pub attempted: i64,
    pub correct: i64,
    pub wrong: i64,
    pub accuracy: f64,
}
