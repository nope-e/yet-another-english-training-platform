use crate::config::AppConfig;
use crate::dto::common::PageData;
use crate::dto::practice::{
    CreateSessionRequest, ListSessionsQuery, PracticeQuestionDto, PracticeSessionItemDto,
    SaveAnswersRequest, SelfGradeRequest, SessionDetailDto, SessionSummaryDto,
    SubmitItemRequest, SubmitSessionRequest,
};
use crate::entities::sea_orm_active_enums::{
    ExamType, GroupType, PracticeMode, QuestionType, SessionItemStatus, SessionStatus,
};
use crate::entities::{
    audio_assets, paper_items, papers, practice_session_items, practice_sessions, question_groups,
    questions, user_answers, user_question_stats,
};
use crate::error::{AppError, AppResult};
use crate::services::group_service::default_section_key;
use crate::services::scoring::{decimal_to_f64, evaluate_session_scores, QuestionScoreInput};
use chrono::Utc;
use rust_decimal::prelude::{FromPrimitive, ToPrimitive};
use rust_decimal::Decimal;
use sea_orm::sea_query::OnConflict;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, DatabaseConnection, EntityTrait, PaginatorTrait,
    QueryFilter, QueryOrder, Set, TransactionTrait,
};
use std::collections::{HashMap, HashSet};

pub(crate) fn sanitize_group_content_for_in_progress(
    group_type: GroupType,
    raw: &serde_json::Value,
) -> serde_json::Value {
    match group_type {
        GroupType::Listening => {
            // Hide transcript text during active session; keep timing metadata for segment playback
            let mut obj = raw.as_object().cloned().unwrap_or_default();
            obj.insert("transcript".to_string(), serde_json::json!([]));
            serde_json::Value::Object(obj)
        }
        GroupType::BankedCloze => {
            // Hide full_text during active session so users cannot peek filled answers via DevTools
            let mut obj = raw.as_object().cloned().unwrap_or_default();
            if let Some(paras) = obj.get("paragraphs").and_then(|v| v.as_array()) {
                let masked: Vec<serde_json::Value> = paras
                    .iter()
                    .map(|p| {
                        serde_json::json!({
                            "masked_text": p.get("masked_text").and_then(|s| s.as_str()).unwrap_or("")
                        })
                    })
                    .collect();
                obj.insert("paragraphs".to_string(), serde_json::Value::Array(masked));
            }
            serde_json::Value::Object(obj)
        }
        _ => raw.clone(),
    }
}

pub async fn create_session(
    db: &DatabaseConnection,
    config: &AppConfig,
    user_id: i64,
    req: CreateSessionRequest,
) -> AppResult<SessionDetailDto> {
    let txn = db.begin().await?;

    let (exam_type, paper_id, item_specs): (
        ExamType,
        Option<i64>,
        Vec<(i64, String, i16)>,
    ) = match req.mode {
        PracticeMode::FullPaper | PracticeMode::CustomPaper => {
            let pid = req
                .paper_id
                .ok_or_else(|| AppError::Validation("整卷或自主组卷模式必须提供 paper_id".into()))?;
            let paper = papers::Entity::find_by_id(pid)
                .one(&txn)
                .await?
                .ok_or_else(|| AppError::NotFound("目标试卷不存在".into()))?;
            if !paper.is_public && paper.created_by != Some(user_id) {
                return Err(AppError::Forbidden("无权练习该私有试卷".into()));
            }
            let pitems = paper_items::Entity::find()
                .filter(paper_items::Column::PaperId.eq(pid))
                .order_by_asc(paper_items::Column::SortOrder)
                .all(&txn)
                .await?;
            if pitems.is_empty() {
                return Err(AppError::BadRequest("该试卷不包含任何题组".into()));
            }
            let specs = pitems
                .into_iter()
                .map(|pi| (pi.group_id, pi.section_key, pi.sort_order))
                .collect();
            (paper.exam_type, Some(pid), specs)
        }
        PracticeMode::GroupDrill => {
            let raw_ids = req
                .group_ids
                .ok_or_else(|| AppError::Validation("分题练习模式必须提供 group_ids".into()))?;
            let mut seen = HashSet::new();
            let group_ids: Vec<i64> = raw_ids.into_iter().filter(|id| seen.insert(*id)).collect();
            if group_ids.is_empty() {
                return Err(AppError::Validation("请至少选择 1 个题组".into()));
            }

            let groups = question_groups::Entity::find()
                .filter(question_groups::Column::Id.is_in(group_ids.clone()))
                .all(&txn)
                .await?;
            let gmap: HashMap<i64, question_groups::Model> =
                groups.into_iter().map(|g| (g.id, g)).collect();
            if gmap.len() != group_ids.len() {
                return Err(AppError::BadRequest("包含不存在的题组 ID".into()));
            }

            let et = req
                .exam_type
                .unwrap_or_else(|| gmap[&group_ids[0]].exam_type);
            let specs = group_ids
                .into_iter()
                .enumerate()
                .map(|(idx, gid)| {
                    let g = &gmap[&gid];
                    let sec = default_section_key(g.group_type, g.sub_category.as_deref(), g.exam_type);
                    (gid, sec, (idx + 1) as i16)
                })
                .collect();
            (et, None, specs)
        }
    };

    // Count objective questions in selected groups
    let group_ids: Vec<i64> = item_specs.iter().map(|(gid, _, _)| *gid).collect();
    let qs = questions::Entity::find()
        .filter(questions::Column::GroupId.is_in(group_ids))
        .all(&txn)
        .await?;
    let total_obj = qs
        .iter()
        .filter(|q| q.question_type != QuestionType::Subjective)
        .count() as i16;

    let session = practice_sessions::ActiveModel {
        user_id: Set(user_id),
        mode: Set(req.mode),
        exam_type: Set(exam_type),
        paper_id: Set(paper_id),
        status: Set(SessionStatus::InProgress),
        is_timed: Set(req.is_timed),
        elapsed_sec: Set(0),
        total_questions: Set(total_obj),
        correct_count: Set(0),
        ..Default::default()
    }
    .insert(&txn)
    .await?;

    for (gid, sec_key, sort_order) in item_specs {
        practice_session_items::ActiveModel {
            session_id: Set(session.id),
            group_id: Set(gid),
            section_key: Set(Some(sec_key)),
            sort_order: Set(sort_order),
            elapsed_sec: Set(0),
            status: Set(SessionItemStatus::Pending),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
    }

    txn.commit().await?;
    get_session_detail(db, config, user_id, session.id).await
}

pub async fn list_sessions(
    db: &DatabaseConnection,
    user_id: i64,
    q: ListSessionsQuery,
) -> AppResult<PageData<SessionSummaryDto>> {
    let page = q.page.max(1);
    let page_size = q.page_size.clamp(1, 100);

    let mut cond = Condition::all().add(practice_sessions::Column::UserId.eq(user_id));
    if let Some(m) = q.mode {
        cond = cond.add(practice_sessions::Column::Mode.eq(m));
    }
    if let Some(et) = q.exam_type {
        cond = cond.add(practice_sessions::Column::ExamType.eq(et));
    }
    if let Some(st) = q.status {
        cond = cond.add(practice_sessions::Column::Status.eq(st));
    }

    let paginator = practice_sessions::Entity::find()
        .filter(cond)
        .order_by_desc(practice_sessions::Column::StartedAt)
        .paginate(db, page_size);
    let total = paginator.num_items().await?;
    let rows = paginator.fetch_page(page - 1).await?;

    let paper_ids: Vec<i64> = rows.iter().filter_map(|s| s.paper_id).collect();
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

    let items = rows
        .into_iter()
        .map(|s| SessionSummaryDto {
            id: s.id,
            mode: s.mode,
            exam_type: s.exam_type,
            paper_id: s.paper_id,
            paper_title: s.paper_id.and_then(|pid| paper_titles.get(&pid).cloned()),
            status: s.status,
            is_timed: s.is_timed,
            elapsed_sec: s.elapsed_sec,
            total_questions: s.total_questions,
            correct_count: s.correct_count,
            objective_score: decimal_to_f64(s.objective_score),
            scaled_score: decimal_to_f64(s.scaled_score),
            started_at: s.started_at,
            submitted_at: s.submitted_at,
        })
        .collect();

    Ok(PageData {
        items,
        total,
        page,
        page_size,
    })
}

pub async fn get_session_detail(
    db: &DatabaseConnection,
    config: &AppConfig,
    user_id: i64,
    session_id: i64,
) -> AppResult<SessionDetailDto> {
    let session = practice_sessions::Entity::find_by_id(session_id)
        .one(db)
        .await?
        .ok_or_else(|| AppError::NotFound("练习会话不存在".into()))?;

    if session.user_id != user_id {
        return Err(AppError::Forbidden("无权访问他人的练习记录".into()));
    }

    let paper = match session.paper_id {
        Some(pid) => papers::Entity::find_by_id(pid).one(db).await?,
        None => None,
    };

    let session_items = practice_session_items::Entity::find()
        .filter(practice_session_items::Column::SessionId.eq(session_id))
        .order_by_asc(practice_session_items::Column::SortOrder)
        .all(db)
        .await?;

    let group_ids: Vec<i64> = session_items.iter().map(|i| i.group_id).collect();
    let groups = if group_ids.is_empty() {
        vec![]
    } else {
        question_groups::Entity::find()
            .filter(question_groups::Column::Id.is_in(group_ids.clone()))
            .all(db)
            .await?
    };
    let group_map: HashMap<i64, question_groups::Model> =
        groups.into_iter().map(|g| (g.id, g)).collect();

    let audio_ids: Vec<i64> = group_map.values().filter_map(|g| g.audio_asset_id).collect();
    let mut audio_map: HashMap<i64, audio_assets::Model> = HashMap::new();
    if !audio_ids.is_empty() {
        for a in audio_assets::Entity::find()
            .filter(audio_assets::Column::Id.is_in(audio_ids))
            .all(db)
            .await?
        {
            audio_map.insert(a.id, a);
        }
    }

    // Load paper_items start_no if tied to a paper
    let mut paper_start_no: HashMap<i64, Option<i16>> = HashMap::new();
    if let Some(pid) = session.paper_id {
        for pi in paper_items::Entity::find()
            .filter(paper_items::Column::PaperId.eq(pid))
            .all(db)
            .await?
        {
            paper_start_no.insert(pi.group_id, pi.start_no);
        }
    }

    // Load all questions for these groups
    let all_questions = if group_ids.is_empty() {
        vec![]
    } else {
        questions::Entity::find()
            .filter(questions::Column::GroupId.is_in(group_ids.clone()))
            .order_by_asc(questions::Column::OrderInGroup)
            .all(db)
            .await?
    };
    let mut questions_by_group: HashMap<i64, Vec<questions::Model>> = HashMap::new();
    let mut question_ids = Vec::with_capacity(all_questions.len());
    for q in all_questions {
        question_ids.push(q.id);
        questions_by_group.entry(q.group_id).or_default().push(q);
    }

    // Load saved answers for this session
    let ans_rows = user_answers::Entity::find()
        .filter(user_answers::Column::SessionId.eq(session_id))
        .all(db)
        .await?;
    let ans_map: HashMap<i64, user_answers::Model> =
        ans_rows.into_iter().map(|a| (a.question_id, a)).collect();

    // Load user_question_stats for bookmark/wrong-book/note display
    let mut uqs_map: HashMap<i64, user_question_stats::Model> = HashMap::new();
    if !question_ids.is_empty() {
        for st in user_question_stats::Entity::find()
            .filter(user_question_stats::Column::UserId.eq(user_id))
            .filter(user_question_stats::Column::QuestionId.is_in(question_ids))
            .all(db)
            .await?
        {
            uqs_map.insert(st.question_id, st);
        }
    }

    let session_submitted = session.status == SessionStatus::Submitted;
    let mut next_dynamic_no: i16 = 1;
    let mut items_dto = Vec::with_capacity(session_items.len());

    for si in session_items {
        let Some(g) = group_map.get(&si.group_id) else {
            continue;
        };
        let reveal_answers = session_submitted || si.status == SessionItemStatus::Completed;
        let is_subjective = matches!(g.group_type, GroupType::Writing | GroupType::Translation);
        let group_start_no = if is_subjective {
            None
        } else if let Some(Some(sn)) = paper_start_no.get(&g.id) {
            Some(*sn)
        } else {
            let cur = next_dynamic_no;
            next_dynamic_no += g.question_count;
            Some(cur)
        };

        let q_models = questions_by_group.remove(&g.id).unwrap_or_default();
        let q_dtos: Vec<PracticeQuestionDto> = q_models
            .into_iter()
            .map(|q| {
                let ans = ans_map.get(&q.id);
                let uqs = uqs_map.get(&q.id);
                let display_no = if q.question_type == QuestionType::Subjective {
                    None
                } else {
                    group_start_no
                        .map(|sn| sn + q.order_in_group - 1)
                        .or(q.default_no)
                };

                PracticeQuestionDto {
                    id: q.id,
                    group_id: q.group_id,
                    order_in_group: q.order_in_group,
                    display_no,
                    default_no: q.default_no,
                    question_type: q.question_type,
                    stem: q.stem,
                    options: q.options,
                    audio_start_sec: q.audio_start_sec,
                    audio_end_sec: q.audio_end_sec,
                    weight: q.weight.to_f64().unwrap_or(1.0),
                    user_answer_id: ans.map(|a| a.id),
                    user_answer: ans.and_then(|a| a.answer_text.clone()),
                    correct_answer: if reveal_answers {
                        q.correct_answer
                    } else {
                        None
                    },
                    reference_answer: if reveal_answers {
                        q.reference_answer
                    } else {
                        None
                    },
                    explanation: if reveal_answers { q.explanation } else { None },
                    is_correct: if reveal_answers {
                        ans.and_then(|a| a.is_correct)
                    } else {
                        None
                    },
                    score: if reveal_answers {
                        ans.and_then(|a| decimal_to_f64(a.score))
                    } else {
                        None
                    },
                    ai_feedback: if reveal_answers {
                        ans.and_then(|a| a.ai_feedback.clone())
                    } else {
                        None
                    },
                    is_in_wrong_book: uqs.map(|s| s.is_in_wrong_book).unwrap_or(false),
                    is_bookmarked: uqs.map(|s| s.is_bookmarked).unwrap_or(false),
                    user_note: uqs.and_then(|s| s.user_note.clone()),
                }
            })
            .collect();

        let (audio_url, audio_duration_sec) = match g.audio_asset_id.and_then(|aid| audio_map.get(&aid)) {
            Some(asset) => (
                Some(config.build_audio_url(asset.id, &asset.storage_path)),
                Some(asset.duration_sec),
            ),
            None => (None, None),
        };

        let content = if reveal_answers {
            g.content.clone()
        } else {
            sanitize_group_content_for_in_progress(g.group_type, &g.content)
        };

        items_dto.push(PracticeSessionItemDto {
            item_id: si.id,
            group_id: g.id,
            section_key: si
                .section_key
                .unwrap_or_else(|| default_section_key(g.group_type, g.sub_category.as_deref(), g.exam_type)),
            sort_order: si.sort_order,
            start_no: group_start_no,
            elapsed_sec: si.elapsed_sec,
            status: si.status,
            exam_type: g.exam_type,
            group_type: g.group_type,
            sub_category: g.sub_category.clone(),
            directions: g.directions.clone(),
            intro: g.intro.clone(),
            title: g.title.clone(),
            content,
            audio_asset_id: g.audio_asset_id,
            audio_url,
            audio_duration_sec,
            audio_start_sec: g.audio_start_sec,
            audio_end_sec: g.audio_end_sec,
            source_year: g.source_year,
            source_month: g.source_month,
            questions: q_dtos,
        });
    }

    Ok(SessionDetailDto {
        id: session.id,
        mode: session.mode,
        exam_type: session.exam_type,
        paper_id: session.paper_id,
        paper_title: paper.as_ref().map(|p| p.title.clone()),
        status: session.status,
        is_timed: session.is_timed,
        time_limit_sec: paper.and_then(|p| p.time_limit_sec),
        elapsed_sec: session.elapsed_sec,
        total_questions: session.total_questions,
        correct_count: session.correct_count,
        objective_score: decimal_to_f64(session.objective_score),
        scaled_score: decimal_to_f64(session.scaled_score),
        section_scores: session.section_scores,
        started_at: session.started_at,
        submitted_at: session.submitted_at,
        items: items_dto,
    })
}

pub async fn save_answers(
    db: &DatabaseConnection,
    user_id: i64,
    session_id: i64,
    req: SaveAnswersRequest,
) -> AppResult<()> {
    let session = practice_sessions::Entity::find_by_id(session_id)
        .one(db)
        .await?
        .ok_or_else(|| AppError::NotFound("练习会话不存在".into()))?;
    if session.user_id != user_id {
        return Err(AppError::Forbidden("无权修改该练习记录".into()));
    }
    if session.status != SessionStatus::InProgress {
        return Err(AppError::BadRequest("该练习已提交或已放弃，无法保存草稿".into()));
    }

    let txn = db.begin().await?;

    if let Some(elapsed) = req.elapsed_sec {
        let mut active_s: practice_sessions::ActiveModel = session.into();
        active_s.elapsed_sec = Set(elapsed.max(0));
        active_s.update(&txn).await?;
    }

    if !req.answers.is_empty() {
        let q_ids: Vec<i64> = req.answers.iter().map(|a| a.question_id).collect();
        let q_rows = questions::Entity::find()
            .filter(questions::Column::Id.is_in(q_ids))
            .all(&txn)
            .await?;
        let q_group_map: HashMap<i64, i64> = q_rows.into_iter().map(|q| (q.id, q.group_id)).collect();
        let now = Utc::now().fixed_offset();

        for entry in req.answers {
            let Some(&gid) = q_group_map.get(&entry.question_id) else {
                continue;
            };
            let model = user_answers::ActiveModel {
                session_id: Set(session_id),
                user_id: Set(user_id),
                group_id: Set(gid),
                question_id: Set(entry.question_id),
                answer_text: Set(entry.answer_text),
                answered_at: Set(now),
                ..Default::default()
            };
            user_answers::Entity::insert(model)
                .on_conflict(
                    OnConflict::columns([
                        user_answers::Column::SessionId,
                        user_answers::Column::QuestionId,
                    ])
                    .update_columns([
                        user_answers::Column::AnswerText,
                        user_answers::Column::AnsweredAt,
                    ])
                    .to_owned(),
                )
                .exec(&txn)
                .await?;
        }
    }

    for item_upd in req.items {
        if let Some(existing) = practice_session_items::Entity::find_by_id(item_upd.item_id)
            .one(&txn)
            .await?
            && existing.session_id == session_id
        {
            let mut am: practice_session_items::ActiveModel = existing.into();
            if let Some(el) = item_upd.elapsed_sec {
                am.elapsed_sec = Set(el.max(0));
            }
            if let Some(st) = item_upd.status {
                am.status = Set(st);
            }
            am.update(&txn).await?;
        }
    }

    txn.commit().await?;
    Ok(())
}

pub async fn submit_session(
    db: &DatabaseConnection,
    config: &AppConfig,
    user_id: i64,
    session_id: i64,
    req: SubmitSessionRequest,
) -> AppResult<SessionDetailDto> {
    let session = practice_sessions::Entity::find_by_id(session_id)
        .one(db)
        .await?
        .ok_or_else(|| AppError::NotFound("练习会话不存在".into()))?;
    if session.user_id != user_id {
        return Err(AppError::Forbidden("无权提交他人的练习记录".into()));
    }
    if session.status == SessionStatus::Submitted {
        return get_session_detail(db, config, user_id, session_id).await;
    }
    if session.status != SessionStatus::InProgress {
        return Err(AppError::BadRequest("该练习已放弃，无法提交".into()));
    }

    let txn = db.begin().await?;
    let now = Utc::now().fixed_offset();

    // Flush final batch of answers if included in submit payload
    if !req.answers.is_empty() {
        let q_ids: Vec<i64> = req.answers.iter().map(|a| a.question_id).collect();
        let q_rows = questions::Entity::find()
            .filter(questions::Column::Id.is_in(q_ids))
            .all(&txn)
            .await?;
        let q_group_map: HashMap<i64, i64> = q_rows.into_iter().map(|q| (q.id, q.group_id)).collect();
        for entry in req.answers {
            let Some(&gid) = q_group_map.get(&entry.question_id) else {
                continue;
            };
            let model = user_answers::ActiveModel {
                session_id: Set(session_id),
                user_id: Set(user_id),
                group_id: Set(gid),
                question_id: Set(entry.question_id),
                answer_text: Set(entry.answer_text),
                answered_at: Set(now),
                ..Default::default()
            };
            user_answers::Entity::insert(model)
                .on_conflict(
                    OnConflict::columns([
                        user_answers::Column::SessionId,
                        user_answers::Column::QuestionId,
                    ])
                    .update_columns([
                        user_answers::Column::AnswerText,
                        user_answers::Column::AnsweredAt,
                    ])
                    .to_owned(),
                )
                .exec(&txn)
                .await?;
        }
    }

    // Load all items, groups, questions, and saved answers
    let items = practice_session_items::Entity::find()
        .filter(practice_session_items::Column::SessionId.eq(session_id))
        .all(&txn)
        .await?;
    let group_ids: Vec<i64> = items.iter().map(|i| i.group_id).collect();
    let groups = question_groups::Entity::find()
        .filter(question_groups::Column::Id.is_in(group_ids.clone()))
        .all(&txn)
        .await?;
    let group_map: HashMap<i64, question_groups::Model> =
        groups.into_iter().map(|g| (g.id, g)).collect();

    let all_questions = questions::Entity::find()
        .filter(questions::Column::GroupId.is_in(group_ids))
        .all(&txn)
        .await?;

    let saved_answers = user_answers::Entity::find()
        .filter(user_answers::Column::SessionId.eq(session_id))
        .all(&txn)
        .await?;
    let ans_map: HashMap<i64, user_answers::Model> =
        saved_answers.into_iter().map(|a| (a.question_id, a)).collect();

    let mut score_inputs = Vec::with_capacity(all_questions.len());
    let already_completed_groups: HashSet<i64> = items
        .iter()
        .filter(|i| i.status == SessionItemStatus::Completed)
        .map(|i| i.group_id)
        .collect();

    for q in &all_questions {
        let Some(g) = group_map.get(&q.group_id) else {
            continue;
        };
        let weight_f64 = q.weight.to_f64().unwrap_or(1.0);
        let ans_opt = ans_map.get(&q.id);

        if q.question_type == QuestionType::Subjective {
            // Ensure an answer row exists so the user can self-grade even if left blank or saved
            let subj_score = ans_opt.and_then(|a| decimal_to_f64(a.score));
            if ans_opt.is_none() {
                user_answers::ActiveModel {
                    session_id: Set(session_id),
                    user_id: Set(user_id),
                    group_id: Set(q.group_id),
                    question_id: Set(q.id),
                    answer_text: Set(Some(String::new())),
                    is_correct: Set(None),
                    score: Set(None),
                    answered_at: Set(now),
                    ..Default::default()
                }
                .insert(&txn)
                .await?;
            }
            score_inputs.push(QuestionScoreInput {
                group_type: g.group_type,
                question_type: q.question_type,
                weight: weight_f64,
                is_correct: None,
                subjective_score: subj_score,
            });
            continue;
        }

        // Objective auto-grading
        let user_ans_clean = ans_opt
            .and_then(|a| a.answer_text.as_deref())
            .map(|s| s.trim().to_uppercase())
            .filter(|s| !s.is_empty());
        let expected = q
            .correct_answer
            .as_deref()
            .map(|s| s.trim().to_uppercase());
        let is_correct = match (&user_ans_clean, &expected) {
            (Some(u), Some(e)) => u == e,
            _ => false,
        };
        let earned_dec = if is_correct { q.weight } else { Decimal::ZERO };

        if let Some(existing_ans) = ans_opt {
            let mut am: user_answers::ActiveModel = existing_ans.clone().into();
            am.is_correct = Set(Some(is_correct));
            am.score = Set(Some(earned_dec));
            am.update(&txn).await?;
        } else {
            user_answers::ActiveModel {
                session_id: Set(session_id),
                user_id: Set(user_id),
                group_id: Set(q.group_id),
                question_id: Set(q.id),
                answer_text: Set(None),
                is_correct: Set(Some(false)),
                score: Set(Some(Decimal::ZERO)),
                answered_at: Set(now),
                ..Default::default()
            }
            .insert(&txn)
            .await?;
        }

        // Upsert user_question_stats only if not already graded via per-group submit
        if !already_completed_groups.contains(&q.group_id) {
            let existing_stat = user_question_stats::Entity::find_by_id((user_id, q.id))
                .one(&txn)
                .await?;
            if let Some(st) = existing_stat {
                let mut am: user_question_stats::ActiveModel = st.clone().into();
                am.attempt_count = Set(st.attempt_count + 1);
                if !is_correct {
                    am.wrong_count = Set(st.wrong_count + 1);
                    am.is_in_wrong_book = Set(true);
                }
                am.last_is_correct = Set(Some(is_correct));
                am.last_answered_at = Set(Some(now));
                am.update(&txn).await?;
            } else {
                user_question_stats::ActiveModel {
                    user_id: Set(user_id),
                    question_id: Set(q.id),
                    group_id: Set(q.group_id),
                    attempt_count: Set(1),
                    wrong_count: Set(if is_correct { 0 } else { 1 }),
                    last_is_correct: Set(Some(is_correct)),
                    last_answered_at: Set(Some(now)),
                    is_in_wrong_book: Set(!is_correct),
                    is_bookmarked: Set(false),
                    ..Default::default()
                }
                .insert(&txn)
                .await?;
            }
        }

        score_inputs.push(QuestionScoreInput {
            group_type: g.group_type,
            question_type: q.question_type,
            weight: weight_f64,
            is_correct: Some(is_correct),
            subjective_score: None,
        });
    }

    // Mark all session items as completed
    for item in items {
        let mut am: practice_session_items::ActiveModel = item.into();
        am.status = Set(SessionItemStatus::Completed);
        am.update(&txn).await?;
    }

    let score_out = evaluate_session_scores(&score_inputs);
    let mut active_s: practice_sessions::ActiveModel = session.into();
    active_s.status = Set(SessionStatus::Submitted);
    if let Some(el) = req.elapsed_sec {
        active_s.elapsed_sec = Set(el.max(0));
    }
    active_s.total_questions = Set(score_out.total_objective_questions);
    active_s.correct_count = Set(score_out.correct_count);
    active_s.objective_score = Set(Some(score_out.objective_score));
    active_s.scaled_score = Set(Some(score_out.scaled_score));
    active_s.section_scores = Set(Some(score_out.section_scores));
    active_s.submitted_at = Set(Some(now));
    active_s.update(&txn).await?;

    txn.commit().await?;
    get_session_detail(db, config, user_id, session_id).await
}

pub async fn submit_session_item(
    db: &DatabaseConnection,
    config: &AppConfig,
    user_id: i64,
    session_id: i64,
    item_id: i64,
    req: SubmitItemRequest,
) -> AppResult<SessionDetailDto> {
    let session = practice_sessions::Entity::find_by_id(session_id)
        .one(db)
        .await?
        .ok_or_else(|| AppError::NotFound("练习会话不存在".into()))?;
    if session.user_id != user_id {
        return Err(AppError::Forbidden("无权提交他人的练习记录".into()));
    }
    if session.status != SessionStatus::InProgress {
        return Err(AppError::BadRequest("该练习已提交或已放弃".into()));
    }
    if session.is_timed {
        return Err(AppError::BadRequest("限时模考模式仅支持整卷统一交卷判分".into()));
    }

    let target_item = practice_session_items::Entity::find_by_id(item_id)
        .one(db)
        .await?
        .ok_or_else(|| AppError::NotFound("题组记录不存在".into()))?;
    if target_item.session_id != session_id {
        return Err(AppError::Forbidden("该题组不属于当前练习会话".into()));
    }
    if target_item.status == SessionItemStatus::Completed {
        return get_session_detail(db, config, user_id, session_id).await;
    }

    let group = question_groups::Entity::find_by_id(target_item.group_id)
        .one(db)
        .await?
        .ok_or_else(|| AppError::NotFound("题组不存在".into()))?;

    let group_questions = questions::Entity::find()
        .filter(questions::Column::GroupId.eq(group.id))
        .all(db)
        .await?;
    let group_q_ids: HashSet<i64> = group_questions.iter().map(|q| q.id).collect();

    let txn = db.begin().await?;
    let now = Utc::now().fixed_offset();

    for entry in req.answers {
        if !group_q_ids.contains(&entry.question_id) {
            continue;
        }
        let model = user_answers::ActiveModel {
            session_id: Set(session_id),
            user_id: Set(user_id),
            group_id: Set(group.id),
            question_id: Set(entry.question_id),
            answer_text: Set(entry.answer_text),
            answered_at: Set(now),
            ..Default::default()
        };
        user_answers::Entity::insert(model)
            .on_conflict(
                OnConflict::columns([
                    user_answers::Column::SessionId,
                    user_answers::Column::QuestionId,
                ])
                .update_columns([
                    user_answers::Column::AnswerText,
                    user_answers::Column::AnsweredAt,
                ])
                .to_owned(),
            )
            .exec(&txn)
            .await?;
    }

    let saved_answers = user_answers::Entity::find()
        .filter(user_answers::Column::SessionId.eq(session_id))
        .filter(user_answers::Column::GroupId.eq(group.id))
        .all(&txn)
        .await?;
    let ans_map: HashMap<i64, user_answers::Model> =
        saved_answers.into_iter().map(|a| (a.question_id, a)).collect();

    for q in &group_questions {
        let ans_opt = ans_map.get(&q.id);
        if q.question_type == QuestionType::Subjective {
            if ans_opt.is_none() {
                user_answers::ActiveModel {
                    session_id: Set(session_id),
                    user_id: Set(user_id),
                    group_id: Set(q.group_id),
                    question_id: Set(q.id),
                    answer_text: Set(Some(String::new())),
                    is_correct: Set(None),
                    score: Set(None),
                    answered_at: Set(now),
                    ..Default::default()
                }
                .insert(&txn)
                .await?;
            }
            continue;
        }

        let user_ans_clean = ans_opt
            .and_then(|a| a.answer_text.as_deref())
            .map(|s| s.trim().to_uppercase())
            .filter(|s| !s.is_empty());
        let expected = q
            .correct_answer
            .as_deref()
            .map(|s| s.trim().to_uppercase());
        let is_correct = match (&user_ans_clean, &expected) {
            (Some(u), Some(e)) => u == e,
            _ => false,
        };
        let earned_dec = if is_correct { q.weight } else { Decimal::ZERO };

        if let Some(existing_ans) = ans_opt {
            let mut am: user_answers::ActiveModel = existing_ans.clone().into();
            am.is_correct = Set(Some(is_correct));
            am.score = Set(Some(earned_dec));
            am.update(&txn).await?;
        } else {
            user_answers::ActiveModel {
                session_id: Set(session_id),
                user_id: Set(user_id),
                group_id: Set(q.group_id),
                question_id: Set(q.id),
                answer_text: Set(None),
                is_correct: Set(Some(false)),
                score: Set(Some(Decimal::ZERO)),
                answered_at: Set(now),
                ..Default::default()
            }
            .insert(&txn)
            .await?;
        }

        let existing_stat = user_question_stats::Entity::find_by_id((user_id, q.id))
            .one(&txn)
            .await?;
        if let Some(st) = existing_stat {
            let mut am: user_question_stats::ActiveModel = st.clone().into();
            am.attempt_count = Set(st.attempt_count + 1);
            if !is_correct {
                am.wrong_count = Set(st.wrong_count + 1);
                am.is_in_wrong_book = Set(true);
            }
            am.last_is_correct = Set(Some(is_correct));
            am.last_answered_at = Set(Some(now));
            am.update(&txn).await?;
        } else {
            user_question_stats::ActiveModel {
                user_id: Set(user_id),
                question_id: Set(q.id),
                group_id: Set(q.group_id),
                attempt_count: Set(1),
                wrong_count: Set(if is_correct { 0 } else { 1 }),
                last_is_correct: Set(Some(is_correct)),
                last_answered_at: Set(Some(now)),
                is_in_wrong_book: Set(!is_correct),
                is_bookmarked: Set(false),
                ..Default::default()
            }
            .insert(&txn)
            .await?;
        }
    }

    let mut item_am: practice_session_items::ActiveModel = target_item.into();
    item_am.status = Set(SessionItemStatus::Completed);
    item_am.update(&txn).await?;

    // Recompute live score snapshot across all completed items so far
    let all_items = practice_session_items::Entity::find()
        .filter(practice_session_items::Column::SessionId.eq(session_id))
        .all(&txn)
        .await?;
    let completed_gids: Vec<i64> = all_items
        .iter()
        .filter(|i| i.status == SessionItemStatus::Completed)
        .map(|i| i.group_id)
        .collect();

    if !completed_gids.is_empty() {
        let comp_groups = question_groups::Entity::find()
            .filter(question_groups::Column::Id.is_in(completed_gids.clone()))
            .all(&txn)
            .await?;
        let g_map: HashMap<i64, question_groups::Model> =
            comp_groups.into_iter().map(|g| (g.id, g)).collect();
        let comp_questions = questions::Entity::find()
            .filter(questions::Column::GroupId.is_in(completed_gids))
            .all(&txn)
            .await?;
        let all_ans = user_answers::Entity::find()
            .filter(user_answers::Column::SessionId.eq(session_id))
            .all(&txn)
            .await?;
        let a_map: HashMap<i64, user_answers::Model> =
            all_ans.into_iter().map(|a| (a.question_id, a)).collect();

        let inputs: Vec<QuestionScoreInput> = comp_questions
            .iter()
            .filter_map(|q| {
                let g = g_map.get(&q.group_id)?;
                let ans = a_map.get(&q.id);
                Some(QuestionScoreInput {
                    group_type: g.group_type,
                    question_type: q.question_type,
                    weight: q.weight.to_f64().unwrap_or(1.0),
                    is_correct: ans.and_then(|a| a.is_correct),
                    subjective_score: if q.question_type == QuestionType::Subjective {
                        ans.and_then(|a| decimal_to_f64(a.score))
                    } else {
                        None
                    },
                })
            })
            .collect();

        let score_out = evaluate_session_scores(&inputs);
        let mut active_s: practice_sessions::ActiveModel = session.into();
        if let Some(el) = req.elapsed_sec {
            active_s.elapsed_sec = Set(el.max(0));
        }
        active_s.correct_count = Set(score_out.correct_count);
        active_s.objective_score = Set(Some(score_out.objective_score));
        active_s.scaled_score = Set(Some(score_out.scaled_score));
        active_s.section_scores = Set(Some(score_out.section_scores));
        active_s.update(&txn).await?;
    }

    txn.commit().await?;
    get_session_detail(db, config, user_id, session_id).await
}

pub async fn self_grade_answer(
    db: &DatabaseConnection,
    config: &AppConfig,
    user_id: i64,
    session_id: i64,
    answer_id: i64,
    req: SelfGradeRequest,
) -> AppResult<SessionDetailDto> {
    let session = practice_sessions::Entity::find_by_id(session_id)
        .one(db)
        .await?
        .ok_or_else(|| AppError::NotFound("练习会话不存在".into()))?;
    if session.user_id != user_id {
        return Err(AppError::Forbidden("无权操作他人的练习记录".into()));
    }
    let answer = user_answers::Entity::find_by_id(answer_id)
        .one(db)
        .await?
        .ok_or_else(|| AppError::NotFound("答题记录不存在".into()))?;
    if answer.session_id != session_id || answer.user_id != user_id {
        return Err(AppError::Forbidden("该答题记录不属于当前练习会话".into()));
    }

    let question = questions::Entity::find_by_id(answer.question_id)
        .one(db)
        .await?
        .ok_or_else(|| AppError::NotFound("题目不存在".into()))?;
    if question.question_type != QuestionType::Subjective {
        return Err(AppError::BadRequest("仅主观题（写作/翻译）支持自评打分".into()));
    }

    let session_submitted = session.status == SessionStatus::Submitted;
    if !session_submitted {
        let item_completed = practice_session_items::Entity::find()
            .filter(practice_session_items::Column::SessionId.eq(session_id))
            .filter(practice_session_items::Column::GroupId.eq(question.group_id))
            .one(db)
            .await?
            .is_some_and(|si| si.status == SessionItemStatus::Completed);
        if !item_completed {
            return Err(AppError::BadRequest("请先提交本题组或交卷后再进行主观题自评".into()));
        }
    }

    let max_weight = question.weight.to_f64().unwrap_or(106.5);
    if req.score < 0.0 || req.score > max_weight {
        return Err(AppError::Validation(format!(
            "自评分数需在 0 到 {:.1} 之间",
            max_weight
        )));
    }

    let txn = db.begin().await?;
    let score_dec = Decimal::from_f64((req.score * 100.0).round() / 100.0)
        .unwrap_or_default()
        .round_dp(2);

    let mut am: user_answers::ActiveModel = answer.into();
    am.score = Set(Some(score_dec));
    if let Some(comment) = req.comment {
        am.ai_feedback = Set(Some(serde_json::json!({
            "source": "self_grade",
            "comment": comment,
            "graded_at": Utc::now().to_rfc3339(),
        })));
    }
    am.update(&txn).await?;

    // Recalculate session score snapshot
    let items = practice_session_items::Entity::find()
        .filter(practice_session_items::Column::SessionId.eq(session_id))
        .all(&txn)
        .await?;
    let group_ids: Vec<i64> = items.iter().map(|i| i.group_id).collect();
    let groups = question_groups::Entity::find()
        .filter(question_groups::Column::Id.is_in(group_ids.clone()))
        .all(&txn)
        .await?;
    let group_map: HashMap<i64, question_groups::Model> =
        groups.into_iter().map(|g| (g.id, g)).collect();
    let all_questions = questions::Entity::find()
        .filter(questions::Column::GroupId.is_in(group_ids))
        .all(&txn)
        .await?;
    let all_answers = user_answers::Entity::find()
        .filter(user_answers::Column::SessionId.eq(session_id))
        .all(&txn)
        .await?;
    let ans_map: HashMap<i64, user_answers::Model> =
        all_answers.into_iter().map(|a| (a.question_id, a)).collect();

    let inputs: Vec<QuestionScoreInput> = all_questions
        .iter()
        .filter_map(|q| {
            let g = group_map.get(&q.group_id)?;
            let ans = ans_map.get(&q.id);
            Some(QuestionScoreInput {
                group_type: g.group_type,
                question_type: q.question_type,
                weight: q.weight.to_f64().unwrap_or(1.0),
                is_correct: ans.and_then(|a| a.is_correct),
                subjective_score: if q.question_type == QuestionType::Subjective {
                    ans.and_then(|a| decimal_to_f64(a.score))
                } else {
                    None
                },
            })
        })
        .collect();

    let score_out = evaluate_session_scores(&inputs);
    let mut active_s: practice_sessions::ActiveModel = session.into();
    active_s.objective_score = Set(Some(score_out.objective_score));
    active_s.scaled_score = Set(Some(score_out.scaled_score));
    active_s.section_scores = Set(Some(score_out.section_scores));
    active_s.update(&txn).await?;

    txn.commit().await?;
    get_session_detail(db, config, user_id, session_id).await
}

pub async fn abandon_session(
    db: &DatabaseConnection,
    user_id: i64,
    session_id: i64,
) -> AppResult<()> {
    let session = practice_sessions::Entity::find_by_id(session_id)
        .one(db)
        .await?
        .ok_or_else(|| AppError::NotFound("练习会话不存在".into()))?;
    if session.user_id != user_id {
        return Err(AppError::Forbidden("无权操作他人的练习记录".into()));
    }
    if session.status != SessionStatus::InProgress {
        return Err(AppError::BadRequest("仅进行中的练习可放弃".into()));
    }
    let mut am: practice_sessions::ActiveModel = session.into();
    am.status = Set(SessionStatus::Abandoned);
    am.update(db).await?;
    Ok(())
}
