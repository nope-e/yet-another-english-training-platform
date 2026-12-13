use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "user_role")]
#[serde(rename_all = "snake_case")]
pub enum UserRole {
    #[sea_orm(string_value = "user")]
    User,
    #[sea_orm(string_value = "admin")]
    Admin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "exam_type")]
#[serde(rename_all = "snake_case")]
pub enum ExamType {
    #[sea_orm(string_value = "cet4")]
    Cet4,
    #[sea_orm(string_value = "cet6")]
    Cet6,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "group_type")]
#[serde(rename_all = "snake_case")]
pub enum GroupType {
    #[sea_orm(string_value = "writing")]
    Writing,
    #[sea_orm(string_value = "listening")]
    Listening,
    #[sea_orm(string_value = "banked_cloze")]
    BankedCloze,
    #[sea_orm(string_value = "long_reading")]
    LongReading,
    #[sea_orm(string_value = "careful_reading")]
    CarefulReading,
    #[sea_orm(string_value = "translation")]
    Translation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "question_type")]
#[serde(rename_all = "snake_case")]
pub enum QuestionType {
    #[sea_orm(string_value = "single_choice")]
    SingleChoice,
    #[sea_orm(string_value = "word_bank")]
    WordBank,
    #[sea_orm(string_value = "paragraph_match")]
    ParagraphMatch,
    #[sea_orm(string_value = "subjective")]
    Subjective,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "paper_type")]
#[serde(rename_all = "snake_case")]
pub enum PaperType {
    #[sea_orm(string_value = "official")]
    Official,
    #[sea_orm(string_value = "custom")]
    Custom,
    #[sea_orm(string_value = "mock")]
    Mock,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "practice_mode")]
#[serde(rename_all = "snake_case")]
pub enum PracticeMode {
    #[sea_orm(string_value = "full_paper")]
    FullPaper,
    #[sea_orm(string_value = "group_drill")]
    GroupDrill,
    #[sea_orm(string_value = "custom_paper")]
    CustomPaper,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "session_status")]
#[serde(rename_all = "snake_case")]
pub enum SessionStatus {
    #[sea_orm(string_value = "in_progress")]
    InProgress,
    #[sea_orm(string_value = "submitted")]
    Submitted,
    #[sea_orm(string_value = "abandoned")]
    Abandoned,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "Enum", enum_name = "session_item_status")]
#[serde(rename_all = "snake_case")]
pub enum SessionItemStatus {
    #[sea_orm(string_value = "pending")]
    Pending,
    #[sea_orm(string_value = "in_progress")]
    InProgress,
    #[sea_orm(string_value = "completed")]
    Completed,
}
