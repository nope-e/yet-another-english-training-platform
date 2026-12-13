use crate::entities::sea_orm_active_enums::{GroupType, QuestionType};
use rust_decimal::prelude::{FromPrimitive, ToPrimitive};
use rust_decimal::Decimal;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct QuestionScoreInput {
    pub group_type: GroupType,
    pub question_type: QuestionType,
    pub weight: f64,
    pub is_correct: Option<bool>,
    pub subjective_score: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SectionScoreBreakdown {
    pub group_type: GroupType,
    pub total_questions: i32,
    pub correct_count: i32,
    pub earned_score: f64,
    pub max_score: f64,
    pub accuracy: f64,
}

#[derive(Debug, Clone)]
pub struct SessionScoreOutput {
    pub total_objective_questions: i16,
    pub correct_count: i16,
    pub objective_score: Decimal,
    pub scaled_score: Decimal,
    pub section_scores: serde_json::Value,
}

/// Evaluate objective & subjective answers and compute CET 710-scale estimated score.
///
/// - Objective questions earn `weight` when `is_correct == Some(true)` (standard CET weights:
///   listening A/B = 7.10, listening C = 14.20, banked_cloze = 3.55, long_reading = 7.10,
///   careful_reading = 14.20; total objective weight = 497.00).
/// - Subjective questions (writing / translation, max 106.50 each) add `subjective_score` once self-graded.
/// - `scaled_score` projects the earned ratio onto the 710-point CET scale (if only objective
///   questions have been graded so far, it estimates equivalent 710 score from objective ratio;
///   when subjective scores are provided, it sums exact objective + subjective scores normalized
///   against the active paper's max weight).
pub fn evaluate_session_scores(inputs: &[QuestionScoreInput]) -> SessionScoreOutput {
    let mut obj_total: i32 = 0;
    let mut obj_correct: i32 = 0;
    let mut obj_earned: f64 = 0.0;
    let mut obj_max: f64 = 0.0;

    let mut subj_earned: f64 = 0.0;
    let mut subj_graded_max: f64 = 0.0;
    let mut has_graded_subj = false;

    let mut by_type: BTreeMap<String, (GroupType, i32, i32, f64, f64)> = BTreeMap::new();

    for q in inputs {
        let key = format!("{:?}", q.group_type);
        let entry = by_type.entry(key).or_insert((q.group_type, 0, 0, 0.0, 0.0));
        entry.1 += 1;
        entry.4 += q.weight;

        if q.question_type == QuestionType::Subjective {
            if let Some(s) = q.subjective_score {
                let clamped = s.clamp(0.0, q.weight);
                subj_earned += clamped;
                subj_graded_max += q.weight;
                entry.3 += clamped;
                has_graded_subj = true;
            }
        } else {
            obj_total += 1;
            obj_max += q.weight;
            if q.is_correct == Some(true) {
                obj_correct += 1;
                obj_earned += q.weight;
                entry.2 += 1;
                entry.3 += q.weight;
            }
        }
    }

    let scaled_f64 = if obj_max > 0.0 || subj_graded_max > 0.0 {
        let graded_max = obj_max + if has_graded_subj { subj_graded_max } else { 0.0 };
        let graded_earned = obj_earned + if has_graded_subj { subj_earned } else { 0.0 };
        // If this is a standard full CET paper (graded_max ~ 710.0), use direct sum;
        // otherwise scale proportionally onto 710.0 so partial/custom/drill sessions have comparable scores.
        if (graded_max - 710.0).abs() < 1.0 {
            graded_earned
        } else if graded_max > 0.0 {
            (graded_earned / graded_max) * 710.0
        } else {
            0.0
        }
    } else {
        0.0
    };

    let sections: Vec<SectionScoreBreakdown> = by_type
        .into_values()
        .map(|(gt, total_q, corr_q, earned, max_s)| {
            let acc = if max_s > 0.0 {
                ((earned / max_s) * 1000.0).round() / 10.0
            } else {
                0.0
            };
            SectionScoreBreakdown {
                group_type: gt,
                total_questions: total_q,
                correct_count: corr_q,
                earned_score: (earned * 100.0).round() / 100.0,
                max_score: (max_s * 100.0).round() / 100.0,
                accuracy: acc,
            }
        })
        .collect();

    let obj_dec = Decimal::from_f64((obj_earned * 100.0).round() / 100.0)
        .unwrap_or_default()
        .round_dp(2);
    let scaled_dec = Decimal::from_f64((scaled_f64 * 10.0).round() / 10.0)
        .unwrap_or_default()
        .round_dp(1);

    let section_json = serde_json::json!({
        "objective_max": (obj_max * 100.0).round() / 100.0,
        "subjective_earned": (subj_earned * 100.0).round() / 100.0,
        "subjective_graded_max": (subj_graded_max * 100.0).round() / 100.0,
        "sections": sections,
    });

    SessionScoreOutput {
        total_objective_questions: obj_total as i16,
        correct_count: obj_correct as i16,
        objective_score: obj_dec,
        scaled_score: scaled_dec,
        section_scores: section_json,
    }
}

pub fn decimal_to_f64(d: Option<Decimal>) -> Option<f64> {
    d.and_then(|v| v.to_f64())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn full_standard_paper(correct_all: bool, subj_score: Option<f64>) -> Vec<QuestionScoreInput> {
        let mut list = Vec::new();
        // Writing
        list.push(QuestionScoreInput {
            group_type: GroupType::Writing,
            question_type: QuestionType::Subjective,
            weight: 106.5,
            is_correct: None,
            subjective_score: subj_score,
        });
        // Listening A+B (15 * 7.1)
        for _ in 0..15 {
            list.push(QuestionScoreInput {
                group_type: GroupType::Listening,
                question_type: QuestionType::SingleChoice,
                weight: 7.1,
                is_correct: Some(correct_all),
                subjective_score: None,
            });
        }
        // Listening C (10 * 14.2)
        for _ in 0..10 {
            list.push(QuestionScoreInput {
                group_type: GroupType::Listening,
                question_type: QuestionType::SingleChoice,
                weight: 14.2,
                is_correct: Some(correct_all),
                subjective_score: None,
            });
        }
        // Banked Cloze (10 * 3.55)
        for _ in 0..10 {
            list.push(QuestionScoreInput {
                group_type: GroupType::BankedCloze,
                question_type: QuestionType::WordBank,
                weight: 3.55,
                is_correct: Some(correct_all),
                subjective_score: None,
            });
        }
        // Long Reading (10 * 7.1)
        for _ in 0..10 {
            list.push(QuestionScoreInput {
                group_type: GroupType::LongReading,
                question_type: QuestionType::ParagraphMatch,
                weight: 7.1,
                is_correct: Some(correct_all),
                subjective_score: None,
            });
        }
        // Careful Reading (10 * 14.2)
        for _ in 0..10 {
            list.push(QuestionScoreInput {
                group_type: GroupType::CarefulReading,
                question_type: QuestionType::SingleChoice,
                weight: 14.2,
                is_correct: Some(correct_all),
                subjective_score: None,
            });
        }
        // Translation
        list.push(QuestionScoreInput {
            group_type: GroupType::Translation,
            question_type: QuestionType::Subjective,
            weight: 106.5,
            is_correct: None,
            subjective_score: subj_score,
        });
        list
    }

    #[test]
    fn perfect_objective_only_estimates_710() {
        let out = evaluate_session_scores(&full_standard_paper(true, None));
        assert_eq!(out.total_objective_questions, 55);
        assert_eq!(out.correct_count, 55);
        assert_eq!(out.objective_score.to_f64().unwrap(), 497.0);
        assert_eq!(out.scaled_score.to_f64().unwrap(), 710.0);
    }

    #[test]
    fn full_paper_with_subjective_self_grade_uses_exact_sum() {
        let out = evaluate_session_scores(&full_standard_paper(true, Some(80.0)));
        // 497.0 + 80.0 + 80.0 = 657.0
        assert_eq!(out.scaled_score.to_f64().unwrap(), 657.0);
    }

    #[test]
    fn custom_partial_paper_scales_dynamically() {
        let mut partial = Vec::new();
        for i in 0..10 {
            partial.push(QuestionScoreInput {
                group_type: GroupType::CarefulReading,
                question_type: QuestionType::SingleChoice,
                weight: 14.2,
                is_correct: Some(i < 5),
                subjective_score: None,
            });
        }
        let out = evaluate_session_scores(&partial);
        assert_eq!(out.total_objective_questions, 10);
        assert_eq!(out.correct_count, 5);
        assert_eq!(out.scaled_score.to_f64().unwrap(), 355.0);
    }
}
