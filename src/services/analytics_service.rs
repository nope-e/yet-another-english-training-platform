use crate::dto::analytics::{AnalyticsOverviewDto, ScoreTrendPointDto, WeaknessItemDto};
use crate::entities::sea_orm_active_enums::{ExamType, GroupType, SessionStatus};
use crate::entities::{papers, practice_sessions, question_groups, user_answers, user_question_stats};
use crate::error::AppResult;
use crate::services::scoring::decimal_to_f64;
use sea_orm::{ColumnTrait, Condition, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder};
use std::collections::{BTreeMap, HashMap};

pub async fn get_overview(
    db: &DatabaseConnection,
    user_id: i64,
    exam_type: Option<ExamType>,
) -> AppResult<AnalyticsOverviewDto> {
    let mut cond = Condition::all().add(practice_sessions::Column::UserId.eq(user_id));
    if let Some(et) = exam_type {
        cond = cond.add(practice_sessions::Column::ExamType.eq(et));
    }
    let sessions = practice_sessions::Entity::find().filter(cond).all(db).await?;

    let total_sessions = sessions.len() as i64;
    let mut submitted_sessions = 0i64;
    let mut total_elapsed_sec = 0i64;
    let mut total_q = 0i64;
    let mut total_correct = 0i64;
    let mut scaled_sum = 0.0f64;
    let mut scaled_cnt = 0i64;
    let mut best_scaled: Option<f64> = None;

    for s in sessions {
        total_elapsed_sec += s.elapsed_sec as i64;
        if s.status == SessionStatus::Submitted {
            submitted_sessions += 1;
            total_q += s.total_questions as i64;
            total_correct += s.correct_count as i64;
            if let Some(sc) = decimal_to_f64(s.scaled_score) {
                scaled_sum += sc;
                scaled_cnt += 1;
                best_scaled = Some(best_scaled.map_or(sc, |b| b.max(sc)));
            }
        }
    }

    let uqs = user_question_stats::Entity::find()
        .filter(user_question_stats::Column::UserId.eq(user_id))
        .all(db)
        .await?;
    let wrong_book_count = uqs.iter().filter(|r| r.is_in_wrong_book).count() as i64;
    let bookmarked_count = uqs.iter().filter(|r| r.is_bookmarked).count() as i64;

    let overall_accuracy = if total_q > 0 {
        ((total_correct as f64 / total_q as f64) * 1000.0).round() / 10.0
    } else {
        0.0
    };
    let average_scaled_score = if scaled_cnt > 0 {
        Some(((scaled_sum / scaled_cnt as f64) * 10.0).round() / 10.0)
    } else {
        None
    };

    Ok(AnalyticsOverviewDto {
        total_sessions,
        submitted_sessions,
        total_questions_answered: total_q,
        overall_accuracy,
        average_scaled_score,
        best_scaled_score: best_scaled,
        total_elapsed_sec,
        wrong_book_count,
        bookmarked_count,
    })
}

pub async fn get_score_trends(
    db: &DatabaseConnection,
    user_id: i64,
    exam_type: Option<ExamType>,
) -> AppResult<Vec<ScoreTrendPointDto>> {
    let mut cond = Condition::all()
        .add(practice_sessions::Column::UserId.eq(user_id))
        .add(practice_sessions::Column::Status.eq(SessionStatus::Submitted));
    if let Some(et) = exam_type {
        cond = cond.add(practice_sessions::Column::ExamType.eq(et));
    }

    let sessions = practice_sessions::Entity::find()
        .filter(cond)
        .order_by_asc(practice_sessions::Column::SubmittedAt)
        .all(db)
        .await?;

    let paper_ids: Vec<i64> = sessions.iter().filter_map(|s| s.paper_id).collect();
    let mut paper_titles: HashMap<i64, String> = HashMap::new();
    if !paper_ids.is_empty() {
        for p in papers::Entity::find()
            .filter(papers::Column::Id.is_in(paper_ids))
            .all(db)
            .await?
        {
            paper_titles.insert(p.id, p.title);
        }
    }

    let points = sessions
        .into_iter()
        .filter_map(|s| {
            let submitted_at = s.submitted_at?;
            let scaled_score = decimal_to_f64(s.scaled_score)?;
            let accuracy = if s.total_questions > 0 {
                ((s.correct_count as f64 / s.total_questions as f64) * 1000.0).round() / 10.0
            } else {
                0.0
            };
            let title = s
                .paper_id
                .and_then(|pid| paper_titles.get(&pid).cloned())
                .unwrap_or_else(|| format!("分题专项 #{}", s.id));
            Some(ScoreTrendPointDto {
                session_id: s.id,
                exam_type: s.exam_type,
                mode: s.mode,
                title,
                scaled_score,
                accuracy,
                submitted_at,
            })
        })
        .collect();

    Ok(points)
}

pub async fn get_weakness_breakdown(
    db: &DatabaseConnection,
    user_id: i64,
    exam_type: Option<ExamType>,
) -> AppResult<Vec<WeaknessItemDto>> {
    let answers = user_answers::Entity::find()
        .filter(user_answers::Column::UserId.eq(user_id))
        .filter(user_answers::Column::IsCorrect.is_not_null())
        .all(db)
        .await?;

    if answers.is_empty() {
        return Ok(vec![]);
    }

    let group_ids: Vec<i64> = answers.iter().map(|a| a.group_id).collect();
    let mut gcond = Condition::all().add(question_groups::Column::Id.is_in(group_ids));
    if let Some(et) = exam_type {
        gcond = gcond.add(question_groups::Column::ExamType.eq(et));
    }
    let group_map: HashMap<i64, question_groups::Model> = question_groups::Entity::find()
        .filter(gcond)
        .all(db)
        .await?
        .into_iter()
        .map(|g| (g.id, g))
        .collect();

    let mut agg: BTreeMap<(String, Option<String>), (GroupType, i64, i64)> = BTreeMap::new();
    for a in answers {
        let Some(g) = group_map.get(&a.group_id) else {
            continue;
        };
        let sub = if g.group_type == GroupType::Listening {
            g.sub_category.clone()
        } else {
            None
        };
        let key = (format!("{:?}", g.group_type), sub);
        let entry = agg.entry(key).or_insert((g.group_type, 0, 0));
        entry.1 += 1;
        if a.is_correct == Some(true) {
            entry.2 += 1;
        }
    }

    let mut result: Vec<WeaknessItemDto> = agg
        .into_iter()
        .map(|((_, sub), (gt, attempted, correct))| {
            let wrong = attempted - correct;
            let accuracy = if attempted > 0 {
                ((correct as f64 / attempted as f64) * 1000.0).round() / 10.0
            } else {
                0.0
            };
            WeaknessItemDto {
                group_type: gt,
                sub_category: sub,
                attempted,
                correct,
                wrong,
                accuracy,
            }
        })
        .collect();

    result.sort_by(|a, b| {
        a.accuracy
            .partial_cmp(&b.accuracy)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    Ok(result)
}
