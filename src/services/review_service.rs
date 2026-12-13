use crate::config::AppConfig;
use crate::dto::common::PageData;
use crate::dto::practice::{CreateSessionRequest, SessionDetailDto};
use crate::dto::review::{
    ReviewListQuery, ReviewQuestionDto, UpdateReviewQuestionRequest, WrongDrillRequest,
};
use crate::entities::sea_orm_active_enums::PracticeMode;
use crate::entities::{question_groups, questions, user_question_stats};
use crate::error::{AppError, AppResult};
use crate::services::practice_service;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, DatabaseConnection, EntityTrait, PaginatorTrait,
    QueryFilter, QueryOrder, Set,
};
use std::collections::{HashMap, HashSet};

pub async fn list_review_questions(
    db: &DatabaseConnection,
    user_id: i64,
    q: ReviewListQuery,
) -> AppResult<PageData<ReviewQuestionDto>> {
    let page = q.page.max(1);
    let page_size = q.page_size.clamp(1, 100);

    let tab = q.tab.as_deref().unwrap_or("wrong");
    let mut cond = Condition::all().add(user_question_stats::Column::UserId.eq(user_id));
    match tab {
        "bookmarked" => {
            cond = cond.add(user_question_stats::Column::IsBookmarked.eq(true));
        }
        "all" => {
            cond = cond.add(
                Condition::any()
                    .add(user_question_stats::Column::IsInWrongBook.eq(true))
                    .add(user_question_stats::Column::IsBookmarked.eq(true)),
            );
        }
        _ => {
            cond = cond.add(user_question_stats::Column::IsInWrongBook.eq(true));
        }
    }

    // Optional exam_type / group_type filtering via group_id lookup
    if q.exam_type.is_some() || q.group_type.is_some() {
        let mut gcond = Condition::all();
        if let Some(et) = q.exam_type {
            gcond = gcond.add(question_groups::Column::ExamType.eq(et));
        }
        if let Some(gt) = q.group_type {
            gcond = gcond.add(question_groups::Column::GroupType.eq(gt));
        }
        let matching_group_ids: Vec<i64> = question_groups::Entity::find()
            .filter(gcond)
            .all(db)
            .await?
            .into_iter()
            .map(|g| g.id)
            .collect();
        if matching_group_ids.is_empty() {
            return Ok(PageData {
                items: vec![],
                total: 0,
                page,
                page_size,
            });
        }
        cond = cond.add(user_question_stats::Column::GroupId.is_in(matching_group_ids));
    }

    let paginator = user_question_stats::Entity::find()
        .filter(cond)
        .order_by_desc(user_question_stats::Column::UpdatedAt)
        .paginate(db, page_size);
    let total = paginator.num_items().await?;
    let rows = paginator.fetch_page(page - 1).await?;

    let q_ids: Vec<i64> = rows.iter().map(|r| r.question_id).collect();
    let g_ids: Vec<i64> = rows.iter().map(|r| r.group_id).collect();

    let q_map: HashMap<i64, questions::Model> = if q_ids.is_empty() {
        HashMap::new()
    } else {
        questions::Entity::find()
            .filter(questions::Column::Id.is_in(q_ids))
            .all(db)
            .await?
            .into_iter()
            .map(|m| (m.id, m))
            .collect()
    };

    let g_map: HashMap<i64, question_groups::Model> = if g_ids.is_empty() {
        HashMap::new()
    } else {
        question_groups::Entity::find()
            .filter(question_groups::Column::Id.is_in(g_ids))
            .all(db)
            .await?
            .into_iter()
            .map(|m| (m.id, m))
            .collect()
    };

    let items = rows
        .into_iter()
        .filter_map(|st| {
            let qm = q_map.get(&st.question_id)?;
            let gm = g_map.get(&st.group_id)?;
            Some(ReviewQuestionDto {
                question_id: st.question_id,
                group_id: st.group_id,
                exam_type: gm.exam_type,
                group_type: gm.group_type,
                sub_category: gm.sub_category.clone(),
                group_title: gm.title.clone(),
                source_year: gm.source_year,
                source_month: gm.source_month,
                default_no: qm.default_no,
                question_type: qm.question_type,
                stem: qm.stem.clone(),
                options: qm.options.clone(),
                correct_answer: qm.correct_answer.clone(),
                attempt_count: st.attempt_count,
                wrong_count: st.wrong_count,
                last_is_correct: st.last_is_correct,
                last_answered_at: st.last_answered_at,
                is_in_wrong_book: st.is_in_wrong_book,
                is_bookmarked: st.is_bookmarked,
                user_note: st.user_note,
            })
        })
        .collect();

    Ok(PageData {
        items,
        total,
        page,
        page_size,
    })
}

pub async fn update_review_question(
    db: &DatabaseConnection,
    user_id: i64,
    question_id: i64,
    req: UpdateReviewQuestionRequest,
) -> AppResult<user_question_stats::Model> {
    let question = questions::Entity::find_by_id(question_id)
        .one(db)
        .await?
        .ok_or_else(|| AppError::NotFound("题目不存在".into()))?;

    if let Some(existing) = user_question_stats::Entity::find_by_id((user_id, question_id))
        .one(db)
        .await?
    {
        let mut am: user_question_stats::ActiveModel = existing.into();
        if let Some(v) = req.is_in_wrong_book {
            am.is_in_wrong_book = Set(v);
        }
        if let Some(v) = req.is_bookmarked {
            am.is_bookmarked = Set(v);
        }
        if let Some(note) = req.user_note {
            let trimmed = note.trim().to_string();
            am.user_note = Set(if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            });
        }
        Ok(am.update(db).await?)
    } else {
        let note = req
            .user_note
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let active = user_question_stats::ActiveModel {
            user_id: Set(user_id),
            question_id: Set(question_id),
            group_id: Set(question.group_id),
            attempt_count: Set(0),
            wrong_count: Set(0),
            is_in_wrong_book: Set(req.is_in_wrong_book.unwrap_or(false)),
            is_bookmarked: Set(req.is_bookmarked.unwrap_or(false)),
            user_note: Set(note),
            ..Default::default()
        };
        Ok(active.insert(db).await?)
    }
}

pub async fn start_wrong_book_drill(
    db: &DatabaseConnection,
    config: &AppConfig,
    user_id: i64,
    req: WrongDrillRequest,
) -> AppResult<SessionDetailDto> {
    let group_ids: Vec<i64> = if let Some(ids) = req.group_ids.filter(|v| !v.is_empty()) {
        ids
    } else {
        let mut stats = user_question_stats::Entity::find()
            .filter(user_question_stats::Column::UserId.eq(user_id))
            .filter(user_question_stats::Column::IsInWrongBook.eq(true))
            .order_by_desc(user_question_stats::Column::LastAnsweredAt)
            .all(db)
            .await?;

        if req.exam_type.is_some() || req.group_type.is_some() {
            let g_ids: Vec<i64> = stats.iter().map(|s| s.group_id).collect();
            if !g_ids.is_empty() {
                let mut gcond = Condition::all().add(question_groups::Column::Id.is_in(g_ids));
                if let Some(et) = req.exam_type {
                    gcond = gcond.add(question_groups::Column::ExamType.eq(et));
                }
                if let Some(gt) = req.group_type {
                    gcond = gcond.add(question_groups::Column::GroupType.eq(gt));
                }
                let allowed: HashSet<i64> = question_groups::Entity::find()
                    .filter(gcond)
                    .all(db)
                    .await?
                    .into_iter()
                    .map(|g| g.id)
                    .collect();
                stats.retain(|s| allowed.contains(&s.group_id));
            }
        }

        let limit = req.limit.clamp(1, 20);
        let mut seen = HashSet::new();
        stats
            .into_iter()
            .filter(|s| seen.insert(s.group_id))
            .take(limit)
            .map(|s| s.group_id)
            .collect()
    };

    if group_ids.is_empty() {
        return Err(AppError::BadRequest("当前条件下错题本为空，暂无可重练的题组".into()));
    }

    practice_service::create_session(
        db,
        config,
        user_id,
        CreateSessionRequest {
            mode: PracticeMode::GroupDrill,
            exam_type: req.exam_type,
            paper_id: None,
            group_ids: Some(group_ids),
            is_timed: false,
        },
    )
    .await
}
