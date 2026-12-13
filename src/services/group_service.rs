use crate::dto::common::PageData;
use crate::dto::group::{FacetCount, GroupFacetsDto, GroupListItemDto, ListGroupsQuery};
use crate::entities::sea_orm_active_enums::{ExamType, GroupType};
use crate::entities::{audio_assets, question_groups, user_question_stats};
use crate::error::AppResult;
use sea_orm::sea_query::{extension::postgres::PgExpr, Expr};
use sea_orm::{
    ColumnTrait, Condition, DatabaseConnection, EntityTrait, FromQueryResult, PaginatorTrait,
    QueryFilter, QueryOrder, Statement,
};
use std::collections::{HashMap, HashSet};

pub async fn list_groups(
    db: &DatabaseConnection,
    user_id: Option<i64>,
    q: ListGroupsQuery,
) -> AppResult<PageData<GroupListItemDto>> {
    let page = q.page.max(1);
    let page_size = q.page_size.clamp(1, 100);

    let mut condition = Condition::all();
    if let Some(et) = q.exam_type {
        condition = condition.add(question_groups::Column::ExamType.eq(et));
    }
    if let Some(gt) = q.group_type {
        condition = condition.add(question_groups::Column::GroupType.eq(gt));
    }
    if let Some(ref sc) = q.sub_category {
        let trimmed = sc.trim();
        if !trimmed.is_empty() {
            condition = condition.add(question_groups::Column::SubCategory.eq(trimmed));
        }
    }
    if let Some(yf) = q.year_from {
        condition = condition.add(question_groups::Column::SourceYear.gte(yf));
    }
    if let Some(yt) = q.year_to {
        condition = condition.add(question_groups::Column::SourceYear.lte(yt));
    }
    if let Some(ref kw) = q.keyword {
        let trimmed = kw.trim();
        if !trimmed.is_empty() {
            let pattern = format!("%{}%", trimmed);
            condition = condition.add(
                Condition::any()
                    .add(Expr::col(question_groups::Column::Title).ilike(&pattern))
                    .add(Expr::col(question_groups::Column::Intro).ilike(&pattern))
                    .add(Expr::col(question_groups::Column::Directions).ilike(&pattern)),
            );
        }
    }

    // Apply user drill filter (undone / done / wrong / bookmarked)
    if let (Some(uid), Some(filter)) = (user_id, &q.drill_filter) {
        let f = filter.trim().to_lowercase();
        if f != "all" && !f.is_empty() {
            let stats = user_question_stats::Entity::find()
                .filter(user_question_stats::Column::UserId.eq(uid))
                .all(db)
                .await?;

            let mut done_groups = HashSet::new();
            let mut wrong_groups = HashSet::new();
            let mut bookmarked_groups = HashSet::new();

            for st in stats {
                if st.attempt_count > 0 {
                    done_groups.insert(st.group_id);
                }
                if st.is_in_wrong_book {
                    wrong_groups.insert(st.group_id);
                }
                if st.is_bookmarked {
                    bookmarked_groups.insert(st.group_id);
                }
            }

            match f.as_str() {
                "undone" => {
                    if !done_groups.is_empty() {
                        condition = condition.add(
                            question_groups::Column::Id
                                .is_not_in(done_groups.into_iter().collect::<Vec<_>>()),
                        );
                    }
                }
                "done" => {
                    if done_groups.is_empty() {
                        return Ok(PageData {
                            items: vec![],
                            total: 0,
                            page,
                            page_size,
                        });
                    }
                    condition = condition.add(
                        question_groups::Column::Id
                            .is_in(done_groups.into_iter().collect::<Vec<_>>()),
                    );
                }
                "wrong" => {
                    if wrong_groups.is_empty() {
                        return Ok(PageData {
                            items: vec![],
                            total: 0,
                            page,
                            page_size,
                        });
                    }
                    condition = condition.add(
                        question_groups::Column::Id
                            .is_in(wrong_groups.into_iter().collect::<Vec<_>>()),
                    );
                }
                "bookmarked" => {
                    if bookmarked_groups.is_empty() {
                        return Ok(PageData {
                            items: vec![],
                            total: 0,
                            page,
                            page_size,
                        });
                    }
                    condition = condition.add(
                        question_groups::Column::Id
                            .is_in(bookmarked_groups.into_iter().collect::<Vec<_>>()),
                    );
                }
                _ => {}
            }
        }
    }

    let paginator = question_groups::Entity::find()
        .filter(condition)
        .order_by_desc(question_groups::Column::SourceYear)
        .order_by_desc(question_groups::Column::SourceMonth)
        .order_by_asc(question_groups::Column::Id)
        .paginate(db, page_size);

    let total = paginator.num_items().await?;
    let groups = paginator.fetch_page(page - 1).await?;

    let group_ids: Vec<i64> = groups.iter().map(|g| g.id).collect();
    let audio_ids: Vec<i64> = groups.iter().filter_map(|g| g.audio_asset_id).collect();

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

    // Aggregate user stats per group_id
    let mut user_stats_map: HashMap<i64, (i64, i64, bool)> = HashMap::new();
    if let (Some(uid), false) = (user_id, group_ids.is_empty()) {
        let rows = user_question_stats::Entity::find()
            .filter(user_question_stats::Column::UserId.eq(uid))
            .filter(user_question_stats::Column::GroupId.is_in(group_ids))
            .all(db)
            .await?;
        for r in rows {
            let entry = user_stats_map.entry(r.group_id).or_insert((0, 0, false));
            entry.0 = entry.0.max(r.attempt_count as i64);
            if r.is_in_wrong_book {
                entry.1 += 1;
            }
            if r.is_bookmarked {
                entry.2 = true;
            }
        }
    }

    let items = groups
        .into_iter()
        .map(|g| {
            let audio_dur = match (g.audio_start_sec, g.audio_end_sec) {
                (Some(s), Some(e)) if e > s => Some((e - s).round()),
                _ => g
                    .audio_asset_id
                    .and_then(|aid| audio_map.get(&aid))
                    .map(|a| a.duration_sec),
            };
            let (attempt_count, wrong_count, has_bookmarked) =
                user_stats_map.get(&g.id).copied().unwrap_or((0, 0, false));
            GroupListItemDto {
                id: g.id,
                exam_type: g.exam_type,
                group_type: g.group_type,
                sub_category: g.sub_category,
                title: g.title,
                intro: g.intro,
                question_count: g.question_count,
                source_year: g.source_year,
                source_month: g.source_month,
                has_audio: g.audio_asset_id.is_some(),
                audio_duration_sec: audio_dur,
                attempt_count,
                wrong_count,
                has_bookmarked,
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

#[derive(FromQueryResult)]
struct RawFacetRow {
    val: String,
    cnt: i64,
}

#[derive(FromQueryResult)]
struct RawYearRow {
    source_year: i16,
}

pub async fn get_facets(
    db: &DatabaseConnection,
    exam_type: Option<ExamType>,
) -> AppResult<GroupFacetsDto> {
    let exam_filter = match exam_type {
        Some(ExamType::Cet4) => "WHERE exam_type = 'cet4'",
        Some(ExamType::Cet6) => "WHERE exam_type = 'cet6'",
        None => "",
    };

    let years: Vec<i16> = RawYearRow::find_by_statement(Statement::from_string(
        sea_orm::DatabaseBackend::Postgres,
        format!(
            "SELECT DISTINCT source_year FROM question_groups {} {} ORDER BY source_year DESC",
            if exam_filter.is_empty() {
                "WHERE source_year IS NOT NULL"
            } else {
                exam_filter
            },
            if exam_filter.is_empty() {
                ""
            } else {
                "AND source_year IS NOT NULL"
            }
        ),
    ))
    .all(db)
    .await?
    .into_iter()
    .map(|r| r.source_year)
    .collect();

    let group_types: Vec<FacetCount> = RawFacetRow::find_by_statement(Statement::from_string(
        sea_orm::DatabaseBackend::Postgres,
        format!(
            "SELECT group_type::text AS val, COUNT(*)::bigint AS cnt FROM question_groups {} GROUP BY group_type ORDER BY group_type",
            exam_filter
        ),
    ))
    .all(db)
    .await?
    .into_iter()
    .map(|r| FacetCount {
        value: r.val,
        count: r.cnt,
    })
    .collect();

    let sub_where = if exam_filter.is_empty() {
        "WHERE sub_category IS NOT NULL".to_string()
    } else {
        format!("{} AND sub_category IS NOT NULL", exam_filter)
    };
    let sub_categories: Vec<FacetCount> = RawFacetRow::find_by_statement(Statement::from_string(
        sea_orm::DatabaseBackend::Postgres,
        format!(
            "SELECT sub_category AS val, COUNT(*)::bigint AS cnt FROM question_groups {} GROUP BY sub_category ORDER BY cnt DESC",
            sub_where
        ),
    ))
    .all(db)
    .await?
    .into_iter()
    .map(|r| FacetCount {
        value: r.val,
        count: r.cnt,
    })
    .collect();

    let _ = Expr::col(question_groups::Column::Id); // keep import clean if extended
    Ok(GroupFacetsDto {
        years,
        group_types,
        sub_categories,
    })
}

pub fn default_section_key(group_type: GroupType, sub_category: Option<&str>, exam_type: ExamType) -> String {
    match group_type {
        GroupType::Writing => "writing".to_string(),
        GroupType::Listening => match (exam_type, sub_category) {
            (ExamType::Cet4, Some("短篇新闻")) => "listening_a".to_string(),
            (ExamType::Cet4, Some("长对话")) => "listening_b".to_string(),
            (ExamType::Cet4, _) => "listening_c".to_string(),
            (ExamType::Cet6, Some("长对话")) => "listening_a".to_string(),
            (ExamType::Cet6, Some("听力篇章")) => "listening_b".to_string(),
            (ExamType::Cet6, _) => "listening_c".to_string(),
        },
        GroupType::BankedCloze => "reading_a".to_string(),
        GroupType::LongReading => "reading_b".to_string(),
        GroupType::CarefulReading => "reading_c".to_string(),
        GroupType::Translation => "translation".to_string(),
    }
}
