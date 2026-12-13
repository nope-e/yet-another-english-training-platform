use crate::config::AppConfig;
use crate::dto::common::PageData;
use crate::dto::paper::{
    AutoGenerateQuota, GenerateCustomPaperRequest, ListPapersQuery, PaperDetailDto,
    PaperItemDetailDto, PaperPreviewDto, PaperSummaryDto, SaveCustomPaperRequest,
};
use crate::dto::practice::{PracticeQuestionDto, PracticeSessionItemDto};
use crate::entities::sea_orm_active_enums::{
    ExamType, GroupType, PaperType, QuestionType, SessionItemStatus, SessionStatus,
};
use crate::entities::{
    audio_assets, paper_items, papers, practice_sessions, question_groups, questions,
    user_question_stats,
};
use crate::error::{AppError, AppResult};
use crate::services::group_service::default_section_key;
use crate::services::practice_service::sanitize_group_content_for_in_progress;
use rand::seq::SliceRandom;
use rust_decimal::prelude::ToPrimitive;
use sea_orm::sea_query::{extension::postgres::PgExpr, Expr};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, DatabaseConnection, EntityTrait, PaginatorTrait,
    QueryFilter, QueryOrder, Set, TransactionTrait,
};
use std::collections::{HashMap, HashSet};

pub async fn list_papers(
    db: &DatabaseConnection,
    user_id: Option<i64>,
    q: ListPapersQuery,
) -> AppResult<PageData<PaperSummaryDto>> {
    let page = q.page.max(1);
    let page_size = q.page_size.clamp(1, 100);

    let mut condition = Condition::all();
    if let Some(pt) = q.paper_type {
        condition = condition.add(papers::Column::PaperType.eq(pt));
    }
    if let Some(et) = q.exam_type {
        condition = condition.add(papers::Column::ExamType.eq(et));
    }
    if let Some(yr) = q.year {
        condition = condition.add(papers::Column::Year.eq(yr));
    }
    if let Some(ref kw) = q.keyword {
        let trimmed = kw.trim();
        if !trimmed.is_empty() {
            condition = condition.add(Expr::col(papers::Column::Title).ilike(format!("%{}%", trimmed)));
        }
    }

    if q.only_mine {
        let uid = user_id.ok_or_else(|| AppError::Unauthorized("请先登录查看我的组卷".into()))?;
        condition = condition.add(papers::Column::CreatedBy.eq(uid));
    } else if let Some(uid) = user_id {
        condition = condition.add(
            Condition::any()
                .add(papers::Column::IsPublic.eq(true))
                .add(papers::Column::CreatedBy.eq(uid)),
        );
    } else {
        condition = condition.add(papers::Column::IsPublic.eq(true));
    }

    let paginator = papers::Entity::find()
        .filter(condition)
        .order_by_desc(papers::Column::Year)
        .order_by_desc(papers::Column::Month)
        .order_by_asc(papers::Column::SetNumber)
        .order_by_desc(papers::Column::CreatedAt)
        .paginate(db, page_size);

    let total = paginator.num_items().await?;
    let rows = paginator.fetch_page(page - 1).await?;

    let paper_ids: Vec<i64> = rows.iter().map(|p| p.id).collect();

    // Load paper_items + group question counts
    let mut group_count_map: HashMap<i64, i64> = HashMap::new();
    let mut question_count_map: HashMap<i64, i64> = HashMap::new();
    if !paper_ids.is_empty() {
        let pitems = paper_items::Entity::find()
            .filter(paper_items::Column::PaperId.is_in(paper_ids.clone()))
            .find_also_related(question_groups::Entity)
            .all(db)
            .await?;
        for (pi, grp) in pitems {
            *group_count_map.entry(pi.paper_id).or_insert(0) += 1;
            if let Some(g) = grp {
                *question_count_map.entry(pi.paper_id).or_insert(0) += g.question_count as i64;
            }
        }
    }

    // Load user's attempt stats for these papers
    type PaperAttemptAgg = (i64, Option<f64>, Option<i64>, Option<String>);
    let mut session_stats: HashMap<i64, PaperAttemptAgg> = HashMap::new();
    if let (Some(uid), false) = (user_id, paper_ids.is_empty()) {
        let sessions = practice_sessions::Entity::find()
            .filter(practice_sessions::Column::UserId.eq(uid))
            .filter(practice_sessions::Column::PaperId.is_in(paper_ids))
            .order_by_desc(practice_sessions::Column::StartedAt)
            .all(db)
            .await?;
        for s in sessions {
            if let Some(pid) = s.paper_id {
                let entry = session_stats.entry(pid).or_insert((0, None, None, None));
                entry.0 += 1;
                if let Some(score) = s.scaled_score.and_then(|d| d.to_f64()) {
                    entry.1 = Some(entry.1.map_or(score, |best| best.max(score)));
                }
                if entry.2.is_none() {
                    entry.2 = Some(s.id);
                    entry.3 = Some(match s.status {
                        SessionStatus::InProgress => "in_progress".to_string(),
                        SessionStatus::Submitted => "submitted".to_string(),
                        SessionStatus::Abandoned => "abandoned".to_string(),
                    });
                }
            }
        }
    }

    let items = rows
        .into_iter()
        .map(|p| {
            let (attempt_count, best_scaled_score, last_session_id, last_session_status) =
                session_stats
                    .get(&p.id)
                    .cloned()
                    .unwrap_or((0, None, None, None));
            PaperSummaryDto {
                id: p.id,
                paper_type: p.paper_type,
                exam_type: p.exam_type,
                title: p.title,
                year: p.year,
                month: p.month,
                set_number: p.set_number,
                created_by: p.created_by,
                is_public: p.is_public,
                time_limit_sec: p.time_limit_sec,
                question_count: *question_count_map.get(&p.id).unwrap_or(&0),
                group_count: *group_count_map.get(&p.id).unwrap_or(&0),
                attempt_count,
                best_scaled_score,
                last_session_id,
                last_session_status,
                created_at: p.created_at,
            }
        })
        .collect();

    Ok(PageData {
        items,
        total,
        page,
        page_size,
    })
}

pub async fn get_paper_detail(
    db: &DatabaseConnection,
    user_id: Option<i64>,
    paper_id: i64,
) -> AppResult<PaperDetailDto> {
    let paper = papers::Entity::find_by_id(paper_id)
        .one(db)
        .await?
        .ok_or_else(|| AppError::NotFound("试卷不存在".into()))?;

    if !paper.is_public && paper.created_by != user_id {
        return Err(AppError::Forbidden("无权查看该私有试卷".into()));
    }

    let rows = paper_items::Entity::find()
        .filter(paper_items::Column::PaperId.eq(paper_id))
        .order_by_asc(paper_items::Column::SortOrder)
        .find_also_related(question_groups::Entity)
        .all(db)
        .await?;

    let mut items = Vec::with_capacity(rows.len());
    for (pi, grp_opt) in rows {
        if let Some(g) = grp_opt {
            items.push(PaperItemDetailDto {
                id: pi.id,
                group_id: pi.group_id,
                section_key: pi.section_key,
                sort_order: pi.sort_order,
                start_no: pi.start_no,
                group_type: g.group_type,
                sub_category: g.sub_category,
                title: g.title,
                intro: g.intro,
                question_count: g.question_count,
                source_year: g.source_year,
                source_month: g.source_month,
            });
        }
    }

    Ok(PaperDetailDto {
        id: paper.id,
        paper_type: paper.paper_type,
        exam_type: paper.exam_type,
        title: paper.title,
        year: paper.year,
        month: paper.month,
        set_number: paper.set_number,
        created_by: paper.created_by,
        is_public: paper.is_public,
        time_limit_sec: paper.time_limit_sec,
        metadata: paper.metadata,
        items,
    })
}

pub async fn get_paper_preview(
    db: &DatabaseConnection,
    config: &AppConfig,
    user_id: Option<i64>,
    paper_id: i64,
) -> AppResult<PaperPreviewDto> {
    let paper = papers::Entity::find_by_id(paper_id)
        .one(db)
        .await?
        .ok_or_else(|| AppError::NotFound("试卷不存在".into()))?;

    if !paper.is_public && paper.created_by != user_id {
        return Err(AppError::Forbidden("无权查看该私有试卷".into()));
    }

    let pitems = paper_items::Entity::find()
        .filter(paper_items::Column::PaperId.eq(paper_id))
        .order_by_asc(paper_items::Column::SortOrder)
        .all(db)
        .await?;

    let group_ids: Vec<i64> = pitems.iter().map(|pi| pi.group_id).collect();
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

    let all_questions = if group_ids.is_empty() {
        vec![]
    } else {
        questions::Entity::find()
            .filter(questions::Column::GroupId.is_in(group_ids))
            .order_by_asc(questions::Column::OrderInGroup)
            .all(db)
            .await?
    };
    let mut questions_by_group: HashMap<i64, Vec<questions::Model>> = HashMap::new();
    let mut total_obj: i16 = 0;
    for q in all_questions {
        if q.question_type != QuestionType::Subjective {
            total_obj += 1;
        }
        questions_by_group.entry(q.group_id).or_default().push(q);
    }

    let mut next_dynamic_no: i16 = 1;
    let mut items_dto = Vec::with_capacity(pitems.len());

    for pi in pitems {
        let Some(g) = group_map.get(&pi.group_id) else {
            continue;
        };
        let is_subjective = matches!(g.group_type, GroupType::Writing | GroupType::Translation);
        let group_start_no = if is_subjective {
            None
        } else if let Some(sn) = pi.start_no {
            Some(sn)
        } else {
            let cur = next_dynamic_no;
            next_dynamic_no += g.question_count;
            Some(cur)
        };

        let q_models = questions_by_group.remove(&g.id).unwrap_or_default();
        let q_dtos: Vec<PracticeQuestionDto> = q_models
            .into_iter()
            .map(|q| {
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
                    user_answer_id: None,
                    user_answer: None,
                    correct_answer: None,
                    reference_answer: None,
                    explanation: None,
                    is_correct: None,
                    score: None,
                    ai_feedback: None,
                    is_in_wrong_book: false,
                    is_bookmarked: false,
                    user_note: None,
                }
            })
            .collect();

        let (audio_url, audio_duration_sec) =
            match g.audio_asset_id.and_then(|aid| audio_map.get(&aid)) {
                Some(asset) => (
                    Some(config.build_audio_url(asset.id, &asset.storage_path)),
                    Some(asset.duration_sec),
                ),
                None => (None, None),
            };

        let content = sanitize_group_content_for_in_progress(g.group_type, &g.content);

        items_dto.push(PracticeSessionItemDto {
            item_id: pi.id,
            group_id: g.id,
            section_key: if pi.section_key.trim().is_empty() {
                default_section_key(g.group_type, g.sub_category.as_deref(), g.exam_type)
            } else {
                pi.section_key
            },
            sort_order: pi.sort_order,
            start_no: group_start_no,
            elapsed_sec: 0,
            status: SessionItemStatus::Pending,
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

    Ok(PaperPreviewDto {
        id: paper.id,
        paper_type: paper.paper_type,
        exam_type: paper.exam_type,
        title: paper.title,
        year: paper.year,
        month: paper.month,
        set_number: paper.set_number,
        created_by: paper.created_by,
        is_public: paper.is_public,
        time_limit_sec: paper.time_limit_sec,
        total_questions: total_obj,
        items: items_dto,
    })
}

pub async fn create_custom_paper(
    db: &DatabaseConnection,
    user_id: i64,
    req: SaveCustomPaperRequest,
) -> AppResult<PaperDetailDto> {
    let title = req.title.trim().to_string();
    if title.is_empty() || title.len() > 150 {
        return Err(AppError::Validation("试卷标题长度需在 1 到 150 个字符之间".into()));
    }
    if req.items.is_empty() {
        return Err(AppError::Validation("自主组卷至少需要包含 1 个题组".into()));
    }

    // Deduplicate preserving order
    let mut seen = HashSet::new();
    let mut ordered_inputs = Vec::new();
    for item in req.items {
        if seen.insert(item.group_id) {
            ordered_inputs.push(item);
        }
    }

    let group_ids: Vec<i64> = ordered_inputs.iter().map(|i| i.group_id).collect();
    let groups = question_groups::Entity::find()
        .filter(question_groups::Column::Id.is_in(group_ids))
        .all(db)
        .await?;
    let group_map: HashMap<i64, question_groups::Model> =
        groups.into_iter().map(|g| (g.id, g)).collect();

    if group_map.len() != ordered_inputs.len() {
        return Err(AppError::BadRequest("包含不存在的题组 ID".into()));
    }

    let txn = db.begin().await?;
    let paper = papers::ActiveModel {
        paper_type: Set(PaperType::Custom),
        exam_type: Set(req.exam_type),
        title: Set(title),
        created_by: Set(Some(user_id)),
        is_public: Set(req.is_public),
        time_limit_sec: Set(req.time_limit_sec),
        metadata: Set(serde_json::json!({ "source": "manual_builder" })),
        ..Default::default()
    }
    .insert(&txn)
    .await?;

    let mut next_no: i16 = 1;
    for (idx, item) in ordered_inputs.into_iter().enumerate() {
        let g = &group_map[&item.group_id];
        let sec_key = item
            .section_key
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| default_section_key(g.group_type, g.sub_category.as_deref(), g.exam_type));

        let is_subjective = matches!(g.group_type, GroupType::Writing | GroupType::Translation);
        let start_no = if is_subjective {
            None
        } else {
            let cur = next_no;
            next_no += g.question_count;
            Some(cur)
        };

        paper_items::ActiveModel {
            paper_id: Set(paper.id),
            group_id: Set(g.id),
            section_key: Set(sec_key),
            sort_order: Set((idx + 1) as i16),
            start_no: Set(start_no),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
    }

    txn.commit().await?;
    get_paper_detail(db, Some(user_id), paper.id).await
}

pub async fn update_custom_paper(
    db: &DatabaseConnection,
    user_id: i64,
    paper_id: i64,
    req: SaveCustomPaperRequest,
) -> AppResult<PaperDetailDto> {
    let existing = papers::Entity::find_by_id(paper_id)
        .one(db)
        .await?
        .ok_or_else(|| AppError::NotFound("试卷不存在".into()))?;

    if existing.paper_type != PaperType::Custom || existing.created_by != Some(user_id) {
        return Err(AppError::Forbidden("仅可编辑自己创建的自主组卷".into()));
    }

    let title = req.title.trim().to_string();
    if title.is_empty() || title.len() > 150 {
        return Err(AppError::Validation("试卷标题长度需在 1 到 150 个字符之间".into()));
    }
    if req.items.is_empty() {
        return Err(AppError::Validation("自主组卷至少需要包含 1 个题组".into()));
    }

    let mut seen = HashSet::new();
    let mut ordered_inputs = Vec::new();
    for item in req.items {
        if seen.insert(item.group_id) {
            ordered_inputs.push(item);
        }
    }

    let group_ids: Vec<i64> = ordered_inputs.iter().map(|i| i.group_id).collect();
    let groups = question_groups::Entity::find()
        .filter(question_groups::Column::Id.is_in(group_ids))
        .all(db)
        .await?;
    let group_map: HashMap<i64, question_groups::Model> =
        groups.into_iter().map(|g| (g.id, g)).collect();
    if group_map.len() != ordered_inputs.len() {
        return Err(AppError::BadRequest("包含不存在的题组 ID".into()));
    }

    let txn = db.begin().await?;
    let mut active: papers::ActiveModel = existing.into();
    active.title = Set(title);
    active.exam_type = Set(req.exam_type);
    active.time_limit_sec = Set(req.time_limit_sec);
    active.is_public = Set(req.is_public);
    active.update(&txn).await?;

    paper_items::Entity::delete_many()
        .filter(paper_items::Column::PaperId.eq(paper_id))
        .exec(&txn)
        .await?;

    let mut next_no: i16 = 1;
    for (idx, item) in ordered_inputs.into_iter().enumerate() {
        let g = &group_map[&item.group_id];
        let sec_key = item
            .section_key
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| default_section_key(g.group_type, g.sub_category.as_deref(), g.exam_type));
        let is_subjective = matches!(g.group_type, GroupType::Writing | GroupType::Translation);
        let start_no = if is_subjective {
            None
        } else {
            let cur = next_no;
            next_no += g.question_count;
            Some(cur)
        };

        paper_items::ActiveModel {
            paper_id: Set(paper_id),
            group_id: Set(g.id),
            section_key: Set(sec_key),
            sort_order: Set((idx + 1) as i16),
            start_no: Set(start_no),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
    }

    txn.commit().await?;
    get_paper_detail(db, Some(user_id), paper_id).await
}

pub async fn delete_custom_paper(
    db: &DatabaseConnection,
    user_id: i64,
    paper_id: i64,
) -> AppResult<()> {
    let existing = papers::Entity::find_by_id(paper_id)
        .one(db)
        .await?
        .ok_or_else(|| AppError::NotFound("试卷不存在".into()))?;

    if existing.paper_type != PaperType::Custom || existing.created_by != Some(user_id) {
        return Err(AppError::Forbidden("仅可删除自己创建的自主组卷".into()));
    }

    papers::Entity::delete_by_id(paper_id).exec(db).await?;
    Ok(())
}

pub async fn generate_custom_paper(
    db: &DatabaseConnection,
    user_id: i64,
    req: GenerateCustomPaperRequest,
) -> AppResult<PaperDetailDto> {
    let quota = match req.template.as_str() {
        "standard_cet" => match req.exam_type {
            ExamType::Cet4 => AutoGenerateQuota {
                writing: 1,
                listening_a: 3,
                listening_b: 2,
                listening_c: 3,
                banked_cloze: 1,
                long_reading: 1,
                careful_reading: 2,
                translation: 1,
            },
            ExamType::Cet6 => AutoGenerateQuota {
                writing: 1,
                listening_a: 2,
                listening_b: 2,
                listening_c: 3,
                banked_cloze: 1,
                long_reading: 1,
                careful_reading: 2,
                translation: 1,
            },
        },
        "reading_focus" => AutoGenerateQuota {
            writing: 0,
            listening_a: 0,
            listening_b: 0,
            listening_c: 0,
            banked_cloze: 1,
            long_reading: 1,
            careful_reading: 2,
            translation: 0,
        },
        "listening_focus" => match req.exam_type {
            ExamType::Cet4 => AutoGenerateQuota {
                writing: 0,
                listening_a: 3,
                listening_b: 2,
                listening_c: 3,
                banked_cloze: 0,
                long_reading: 0,
                careful_reading: 0,
                translation: 0,
            },
            ExamType::Cet6 => AutoGenerateQuota {
                writing: 0,
                listening_a: 2,
                listening_b: 2,
                listening_c: 3,
                banked_cloze: 0,
                long_reading: 0,
                careful_reading: 0,
                translation: 0,
            },
        },
        "custom_quota" => req
            .quota
            .ok_or_else(|| AppError::Validation("custom_quota 模板需要提供 quota 配额".into()))?,
        other => {
            return Err(AppError::Validation(format!(
                "不支持的组卷模板: {}",
                other
            )))
        }
    };

    let mut cond = Condition::all().add(question_groups::Column::ExamType.eq(req.exam_type));
    if let Some(yf) = req.year_from {
        cond = cond.add(question_groups::Column::SourceYear.gte(yf));
    }
    if let Some(yt) = req.year_to {
        cond = cond.add(question_groups::Column::SourceYear.lte(yt));
    }

    let mut excluded_ids = HashSet::new();
    if req.exclude_done {
        let stats = user_question_stats::Entity::find()
            .filter(user_question_stats::Column::UserId.eq(user_id))
            .all(db)
            .await?;
        for s in stats {
            if s.attempt_count > 0 {
                excluded_ids.insert(s.group_id);
            }
        }
    }

    let all_candidates = question_groups::Entity::find().filter(cond).all(db).await?;
    let mut buckets: HashMap<&'static str, Vec<question_groups::Model>> = HashMap::new();

    for g in all_candidates {
        if excluded_ids.contains(&g.id) {
            continue;
        }
        let sec = match g.group_type {
            GroupType::Writing => "writing",
            GroupType::Listening => match (req.exam_type, g.sub_category.as_deref()) {
                (ExamType::Cet4, Some("短篇新闻")) => "listening_a",
                (ExamType::Cet4, Some("长对话")) => "listening_b",
                (ExamType::Cet4, _) => "listening_c",
                (ExamType::Cet6, Some("长对话")) => "listening_a",
                (ExamType::Cet6, Some("听力篇章")) => "listening_b",
                (ExamType::Cet6, _) => "listening_c",
            },
            GroupType::BankedCloze => "reading_a",
            GroupType::LongReading => "reading_b",
            GroupType::CarefulReading => "reading_c",
            GroupType::Translation => "translation",
        };
        buckets.entry(sec).or_default().push(g);
    }

    let plan: [(&'static str, usize); 8] = [
        ("writing", quota.writing),
        ("listening_a", quota.listening_a),
        ("listening_b", quota.listening_b),
        ("listening_c", quota.listening_c),
        ("reading_a", quota.banked_cloze),
        ("reading_b", quota.long_reading),
        ("reading_c", quota.careful_reading),
        ("translation", quota.translation),
    ];

    let mut rng = rand::thread_rng();
    let mut selected: Vec<(String, question_groups::Model)> = Vec::new();
    for (sec, count) in plan {
        if count == 0 {
            continue;
        }
        if let Some(pool) = buckets.get_mut(sec) {
            pool.shuffle(&mut rng);
            for g in pool.iter().take(count) {
                selected.push((sec.to_string(), g.clone()));
            }
        }
    }

    if selected.is_empty() {
        return Err(AppError::BadRequest(
            "当前筛选条件下没有足够的可用题组，请放宽年份或关闭“排除已做”后重试".into(),
        ));
    }

    let default_title = format!(
        "{} {} · {}",
        match req.exam_type {
            ExamType::Cet4 => "CET-4",
            ExamType::Cet6 => "CET-6",
        },
        match req.template.as_str() {
            "standard_cet" => "智能标准全卷",
            "reading_focus" => "阅读冲刺特训卷",
            "listening_focus" => "听力专项特训卷",
            _ => "自主配额随机卷",
        },
        chrono::Local::now().format("%m-%d %H:%M")
    );
    let title = req
        .title
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(default_title);

    let default_time = match req.template.as_str() {
        "standard_cet" => Some(7500),
        "reading_focus" => Some(2400),
        "listening_focus" => Some(1800),
        _ => None,
    };

    let txn = db.begin().await?;
    let paper = papers::ActiveModel {
        paper_type: Set(PaperType::Custom),
        exam_type: Set(req.exam_type),
        title: Set(title),
        created_by: Set(Some(user_id)),
        is_public: Set(false),
        time_limit_sec: Set(req.time_limit_sec.or(default_time)),
        metadata: Set(serde_json::json!({
            "source": "auto_generate",
            "template": req.template,
        })),
        ..Default::default()
    }
    .insert(&txn)
    .await?;

    let mut next_no: i16 = 1;
    for (idx, (sec_key, g)) in selected.into_iter().enumerate() {
        let is_subjective = matches!(g.group_type, GroupType::Writing | GroupType::Translation);
        let start_no = if is_subjective {
            None
        } else {
            let cur = next_no;
            next_no += g.question_count;
            Some(cur)
        };
        paper_items::ActiveModel {
            paper_id: Set(paper.id),
            group_id: Set(g.id),
            section_key: Set(sec_key),
            sort_order: Set((idx + 1) as i16),
            start_no: Set(start_no),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
    }

    txn.commit().await?;
    get_paper_detail(db, Some(user_id), paper.id).await
}
