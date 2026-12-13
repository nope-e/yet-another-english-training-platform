# CET-4 / CET-6 英语练习平台实现计划

## Goal Description

基于当前工作区已准备好的 PostgreSQL 数据库结构（[001_init.sql](file:///d:/code/projects/yet-another-english-training-platform/001_init.sql)）、位于 `data/` 子模块的 152 套四六级真题数据（[data/cet4_full_papers.json](file:///d:/code/projects/yet-another-english-training-platform/data/cet4_full_papers.json)、[data/cet6_full_papers.json](file:///d:/code/projects/yet-another-english-training-platform/data/cet6_full_papers.json)，2015–2026 年各 76 套）以及全部 152 个本地 `.m4a` 听力音频文件（`data/audio/`），构建一个前后端分离的 CET 练习平台：

- **三大核心练习模式**：
  1. **整卷练习（`full_paper`）**：完整模拟四/六级考试流程（写作 → 听力 → 选词填空 → 长篇阅读 → 仔细阅读 → 翻译），支持限时模考与自由练习切换。
  2. **分题练习（`group_drill`）**：按级别（CET-4/6）、题型、听力子分类（短篇新闻/长对话/听力篇章/讲座）、年份、做题状态（未做/已做/错题/收藏）精准筛选题组专项突破。
  3. **自主组卷练习（`custom_paper`）**：支持「手动挑选题组 + 排序 + 设定时限」以及「按标准卷或自定义题型配额一键随机抽题组卷」，保存为个人试卷并支持反复刷题与公开分享。
- **核心增强能力**：
  - 完整注册登录（Argon2id + JWT）+ 种子演示账号。
  - 听力精听增强（HTTP Range 字节流、段落/题目级时间轴点击跳转、原文显隐与同步高亮、倍速、AB 复读）。
  - 主观题（写作/翻译）草稿防抖自动保存、字数统计、提交后自评打分与个人笔记（预留 `ai_feedback` 字段）。
  - 错题本、收藏夹、个人笔记与一键错题重练。
  - 学习数据统计看板（正确率、题型薄弱项、710 分制估分趋势、刷题活跃记录）。
- **技术栈**：
  - **数据库**：PostgreSQL 14+（复用 `001_init.sql` 的 10 张表 + 8 个原生 ENUM）。
  - **后端**：Rust + `actix-web` + `sea-orm` + `thiserror` + `anyhow` + `argon2` + `jsonwebtoken`。
  - **前端**：Vue 3 + TypeScript + Vite + Pinia + Vue Router + Element Plus + Tailwind CSS + ECharts。

---

## User Review Required

> [!IMPORTANT]
> **1. 数据库初始化与导入策略**
> 工作区已存在完整的 [001_init.sql](file:///d:/code/projects/yet-another-english-training-platform/001_init.sql)。计划将 `001_init.sql` 作为基线 Schema（零破坏性修改），由独立 Python 脚本 `scripts/import_data.py` 幂等导入 `data/` 中的 152 套真题、152 份音频元数据与 1,598 个去重后的独立题组；演示账号（`demo / demo123456`）由 Rust 后端启动时按环境变量 `SEED_DEMO_USER=true` 自动幂等写入（复用后端 Argon2id 逻辑）。
> 请确认你在本地通过 DataGrip 连接 PostgreSQL 时是否已经执行过 `001_init.sql`，以及希望使用的数据库连接串约定（默认通过 `backend/.env` 的 `DATABASE_URL` 配置）。

> [!NOTE]
> **2. 数据边界发现与兼容策略**
> 经对现有 JSON 数据扫描：
> - 152 套试卷中 `2023年3月大学英语四级真题（第3套）` 缺少仔细阅读（客观题 45 道而非 55 道），其余 151 套均为标准 55 道客观题。
> - 跨套卷（如 set1 与 set3）存在 **452 处**相同题组（CET-4 重复 238 组，CET-6 重复 214 组，卷内 0 重复），去重后实际入库 **1,598 个** `question_groups`。
> - 导入器与 710 分制估分引擎将完全按实际题目动态计算权重，不写死 55 题假设。

> [!TIP]
> **3. 仓库目录规划（代码与数据分离）**
> 真题 JSON 与 1.62 GB 音频已独立为 `cet-exam-data` 仓库，并通过 Git Submodule 挂载于 `data/`（代码仓自身仅 KB 级）。后端通过 `DATA_DIR`（默认 `../data`）与 `AUDIO_PUBLIC_BASE_URL`（可选，用于未来无缝切对象存储/CDN）解耦数据路径：
> ```text
> yet-another-english-training-platform/
> ├── .gitmodules                # 指向 cet-exam-data 子模块
> ├── .gitignore
> ├── 001_init.sql               # 数据库基线初始化脚本
> ├── cet_exam_schema.json       # 真题数据结构契约 Schema
> ├── data/                      # [SUBMODULE] cet-exam-data (cet4/6 JSON + audio/)
> ├── scripts/                   # [NEW] Python 幂等数据导入脚本 (import_data.py)
> ├── backend/                   # [NEW] Rust + Actix-web + SeaORM 后端
> └── frontend/                  # [NEW] Vue 3 + Vite + Pinia + Element Plus + Tailwind 前端
> ```

---

## System Architecture

```mermaid
flowchart TB
    subgraph Client["前端 (Vue 3 + TypeScript + Vite)"]
        UI["Element Plus + Tailwind CSS UI"]
        Router["Vue Router (认证守卫 / 练习布局)"]
        Pinia["Pinia Stores (auth / practice / builder / analytics)"]
        Audio["HTML5 Audio 精听引擎 (分段/时间轴/AB复读)"]
        API["Axios Client (JWT拦截 + 统一错误提示)"]
    end

    subgraph Server["后端 (Rust + Actix-web 4)"]
        MW["CORS / Logger / JWT Auth Extractor"]
        Handlers["Handlers (DTO校验 + 响应封装)"]
        Err["Error Layer (thiserror AppError + anyhow::Error)"]
        Services["Domain Services (Paper / Drill / Builder / Session / Scoring / Stats)"]
        Media["Audio Stream Service (NamedFile + HTTP 206 Range)"]
        ORM["SeaORM Entities & Queries"]
    end

    subgraph Tooling["数据导入工具 (Python 3.12)"]
        Importer["scripts/import_data.py (幂等导入 + SHA-256去重)"]
    end

    subgraph Storage["存储层"]
        PG[("PostgreSQL 14+\n10 Tables + 8 Native Enums")]
        FS["本地数据子模块\ndata/audio/cet4 & data/audio/cet6 (.m4a)"]
    end

    UI --> Pinia --> API --> MW --> Handlers --> Services --> ORM --> PG
    Handlers --> Err
    Audio -- "GET /api/v1/audio/:id (Range: bytes=...)" --> Media --> FS
    Importer --> PG
    Importer --> FS
```

---

## Proposed Changes

### 1. 后端工程与核心基础设施 (`backend/`)

#### 项目初始化（使用官方 Cargo 脚手架）
- 执行 `cargo new backend` 创建标准 Rust 工程，并通过 `cargo add` 添加依赖（不手写裸 `Cargo.toml`）。
- 若需生成 SeaORM 实体，优先保证与 [001_init.sql](file:///d:/code/projects/yet-another-english-training-platform/001_init.sql) 100% 精确一致（如本机安装或启用 `sea-orm-cli` 则直接用 `sea-orm-cli generate entity` 生成）。

核心依赖规划：
- **Web 框架**：`actix-web`、`actix-cors`、`actix-files`、`tokio`（`features = ["full"]`）
- **ORM 与数据库**：`sea-orm`（`features = ["sqlx-postgres", "runtime-tokio-rustls", "macros", "with-chrono", "with-json", "with-uuid", "with-rust_decimal"]`）、`rust_decimal`
- **错误处理**：`thiserror`、`anyhow`
- **序列化与校验**：`serde`（`features = ["derive"]`）、`serde_json`、`validator`（`features = ["derive"]`）、`uuid`（`features = ["v4", "serde"]`）、`chrono`（`features = ["serde"]`）
- **认证与安全**：`argon2`、`jsonwebtoken`、`rand`
- **配置与日志**：`dotenvy`、`tracing`、`tracing-subscriber`（`features = ["env-filter"]`）

目录结构：
```text
backend/
├── Cargo.toml
├── .env.example
└── src/
    ├── main.rs                    # Actix-web 启动、路由挂载、AppState 初始化、可选演示账号初始化
    ├── lib.rs                     # 导出模块供集成测试复用
    ├── config.rs                  # 环境变量配置加载 (DATABASE_URL, JWT_SECRET, DATA_DIR, AUDIO_PUBLIC_BASE_URL...)
    ├── error.rs                   # thiserror + anyhow 统一错误处理与 ResponseError 实现
    ├── db.rs                      # SeaORM DatabaseConnection 连接池初始化
    ├── entities/                  # SeaORM 实体与原生 ENUM 映射 (精确对齐 001_init.sql)
    │   ├── mod.rs
    │   ├── prelude.rs
    │   ├── sea_orm_active_enums.rs
    │   ├── users.rs
    │   ├── audio_assets.rs
    │   ├── question_groups.rs
    │   ├── questions.rs
    │   ├── tags.rs
    │   ├── question_group_tags.rs
    │   ├── papers.rs
    │   ├── paper_items.rs
    │   ├── practice_sessions.rs
    │   ├── practice_session_items.rs
    │   ├── user_answers.rs
    │   └── user_question_stats.rs
    ├── auth/
    │   ├── mod.rs
    │   ├── jwt.rs                 # JWT 签发与校验
    │   ├── password.rs            # Argon2id 哈希与验证
    │   └── extractor.rs           # AuthUser / OptionalAuthUser (实现 actix_web::FromRequest)
    ├── dto/                       # 请求/响应 DTO 与分页包装
    │   ├── mod.rs
    │   ├── common.rs              # ApiResponse<T>, PageQuery, PageData<T>
    │   ├── auth.rs
    │   ├── paper.rs
    │   ├── group.rs
    │   ├── practice.rs
    │   ├── review.rs
    │   └── analytics.rs
    ├── services/                  # 核心业务逻辑（内部使用 anyhow::Context 传播上下文）
    │   ├── mod.rs
    │   ├── auth_service.rs
    │   ├── paper_service.rs       # 官卷列表/详情 + 自主组卷 CRUD + 智能随机组卷
    │   ├── group_service.rs       # 题库筛选、分题搜索、全文检索
    │   ├── practice_service.rs    # 创建会话(3种模式)、自动保存答案、交卷判分、自评
    │   ├── scoring.rs             # CET 客观题判分 + 710分制动态折算引擎
    │   ├── review_service.rs      # 错题本、收藏夹、个人笔记、一键错题重练
    │   └── analytics_service.rs   # 学习概览、分数趋势、题型正确率分析
    └── handlers/                  # Actix-web 路由处理器（薄层：校验 -> service -> ApiResponse）
        ├── mod.rs
        ├── auth.rs
        ├── papers.rs
        ├── groups.rs
        ├── practice.rs
        ├── review.rs
        ├── analytics.rs
        └── audio.rs               # 本地 data/audio/*.m4a 字节流 Range 响应
```

---

#### [NEW] `backend/src/error.rs`（`thiserror` + `anyhow` 双层错误处理设计）

采用 Rust 生产级双层错误处理模式：
- **边界层（`thiserror`）**：定义 `AppError` 枚举，明确区分可预期业务错误（400 / 401 / 403 / 404 / 409 / 422）与不可预期内部错误（500），直接实现 `actix_web::ResponseError`。
- **内部实现层（`anyhow`）**：底层 I/O、音频元数据解析、数据导入器、复杂组合查询使用 `anyhow::Result<T>` 配合 `.context("...")` 附带调用链上下文，通过 `#[from] anyhow::Error` 自动收敛到 `AppError::Internal`，在服务端通过 `tracing::error!("{:?}", err)` 打印完整错误链，对外只返回安全脱敏的 JSON 响应。

```rust
use actix_web::{http::StatusCode, HttpResponse, ResponseError};
use serde::Serialize;
use thiserror::Error;

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("请求参数无效: {0}")]
    BadRequest(String),

    #[error("未登录或令牌已失效: {0}")]
    Unauthorized(String),

    #[error("无权执行该操作: {0}")]
    Forbidden(String),

    #[error("资源不存在: {0}")]
    NotFound(String),

    #[error("资源冲突: {0}")]
    Conflict(String),

    #[error("参数校验失败: {0}")]
    Validation(String),

    #[error("数据库操作异常")]
    Database(#[source] sea_orm::DbErr),

    #[error("内部服务错误")]
    Internal(#[from] anyhow::Error),
}

impl From<sea_orm::DbErr> for AppError {
    fn from(err: sea_orm::DbErr) -> Self {
        match &err {
            sea_orm::DbErr::RecordNotFound(msg) => AppError::NotFound(msg.clone()),
            // 针对 PostgreSQL 唯一约束冲突 (23505) 自动映射为 409 Conflict
            sea_orm::DbErr::Query(sea_orm::RuntimeErr::SqlxError(sqlx_err))
                if sqlx_err.as_database_error().and_then(|e| e.code()).as_deref() == Some("23505") =>
            {
                AppError::Conflict("记录已存在，违反唯一性约束".to_string())
            }
            _ => AppError::Database(err),
        }
    }
}

#[derive(Serialize)]
struct ErrorBody {
    code: &'static str,
    message: String,
}

impl ResponseError for AppError {
    fn status_code(&self) -> StatusCode {
        match self {
            Self::BadRequest(_) => StatusCode::BAD_REQUEST,
            Self::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            Self::Forbidden(_) => StatusCode::FORBIDDEN,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::Validation(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::Database(_) | Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn error_response(&self) -> HttpResponse {
        match self {
            Self::Database(e) => tracing::error!(error = ?e, "Database error"),
            Self::Internal(e) => tracing::error!(error = ?e, "Internal anyhow error chain"),
            _ => tracing::warn!(error = %self, "Client error"),
        }
        let (code, message) = match self {
            Self::BadRequest(m) => ("BAD_REQUEST", m.clone()),
            Self::Unauthorized(m) => ("UNAUTHORIZED", m.clone()),
            Self::Forbidden(m) => ("FORBIDDEN", m.clone()),
            Self::NotFound(m) => ("NOT_FOUND", m.clone()),
            Self::Conflict(m) => ("CONFLICT", m.clone()),
            Self::Validation(m) => ("VALIDATION_ERROR", m.clone()),
            Self::Database(_) | Self::Internal(_) => {
                ("INTERNAL_ERROR", "服务器内部错误，请稍后重试".to_string())
            }
        };
        HttpResponse::build(self.status_code()).json(ErrorBody { code, message })
    }
}
```

---

### 2. Python 数据导入与去重脚本 (`scripts/`)

#### [NEW] `scripts/import_data.py` & `scripts/requirements.txt`
使用独立 Python 3.12 脚本实现幂等导入（仅依赖 `psycopg[binary]`，SHA-256 哈希与 `.m4a` MP4 `mvhd` 时长解析全部用标准库实现，支持 `--data-dir ./data`、`--database-url` 与 `--dry-run` 预演模式，重复执行不产生脏数据）：

1. **数据源加载**：读取 `DATA_DIR/cet4_full_papers.json` 与 `DATA_DIR/cet6_full_papers.json`，并校验对应音频文件存在于 `DATA_DIR/{audio.file_path}`（如 `data/audio/cet4/2026-06-set1.m4a`）。
2. **音频资产入库（`audio_assets`）**：
   - 保持 `storage_path` 为规范相对路径（如 `audio/cet4/2026-06-set1.m4a`），与 `DATA_DIR` 和未来 CDN/对象存储前缀完全解耦。
   - 生成唯一 `source_key`（如 `cet4_2026_06_set1`），读取真实 `file_size`，通过纯 Python MP4 `moov/mvhd` atom 解析精确读取 `.m4a` 时长 `duration_sec`（异常时回退至该卷最大 `audio_end_sec + 10.0`）。
   - 使用 `ON CONFLICT (source_key) DO NOTHING` 幂等插入并缓存 `file_path -> audio_asset_id`。
3. **题组与小题入库（`question_groups` + `questions`）**：
   - 按各题型计算规范化 SHA-256 `content_hash`（`json.dumps(..., sort_keys=True, ensure_ascii=False, separators=(",", ":"))`）：
     - `writing`: `sha256(exam_type + "|writing|" + directions)` → 建 1 条 `question_type = 'subjective'`, `weight = 106.50`
     - `listening`: `sha256(exam_type + "|listening|" + canonical_json(transcript, questions))` → 存入 `content = { transcript, audio_timing: { passage_range, questions_range, paragraph_ranges } }`、`audio_asset_id`、`audio_start_sec`（`passage_range.start`）、`audio_end_sec`（`questions_range.end` 或 `passage_range.end`）；按每道小题写入 `questions`（`single_choice`，附带 `audio_start_sec` / `audio_end_sec` 来自 `question_ranges`）。
     - `banked_cloze`: `sha256(exam_type + "|banked_cloze|" + canonical_json(paragraphs, word_bank, answers))` → `content = { paragraphs, word_bank }`；将 `answers` 按题号升序展开为 10 条 `questions`（`word_bank`, `correct_answer = label`, `weight = 3.55`）。
     - `long_reading`: `sha256(exam_type + "|long_reading|" + canonical_json(title, paragraphs, statements))` → `content = { paragraphs }`；展开为 10 条 `questions`（`paragraph_match`, `stem = statement`, `correct_answer = answer`, `weight = 7.10`）。
     - `careful_reading`: `sha256(exam_type + "|careful_reading|" + canonical_json(paragraphs, questions))` → `content = { passage_label, paragraphs }`；展开为 5 条 `questions`（`single_choice`, `weight = 14.20`）。
     - `translation`: `sha256(exam_type + "|translation|" + passage)` → `content = { passage }`；建 1 条 `subjective`, `weight = 106.50`。
   - 若 `content_hash` 已存在，直接复用已入库的 `group_id`（自动合并跨套卷重复的 452 组题目）。
4. **官卷与卷目关联（`papers` + `paper_items`）**：
   - 以 `source_uuid` 幂等插入 `papers(paper_type='official', time_limit_sec=7500)`。
   - 按标准顺序写入 `paper_items`：`writing` (`sort_order=1`) → `listening_a/b/c` → `reading_a` → `reading_b` → `reading_c` → `translation`，精确记录每组的 `start_no`。
   - 每套试卷在单个事务（savepoint）内执行，结束后输出导入统计汇总（新增/复用试卷数、音频数、题组数、小题数）。
5. **演示账号初始化**：由 Rust 后端启动时根据 `SEED_DEMO_USER=true` 自动幂等检查并写入 `demo / demo123456`（复用后端 Argon2id 哈希实现，避免 Python 额外引入加密依赖）。

---

### 3. 核心业务服务与 REST API 契约 (`backend/src/handlers/`, `backend/src/services/`)

统一路径前缀 `/api/v1`，统一成功响应体 `{ "data": T }`：

| 模块 | 方法与路径 | 说明 |
| :--- | :--- | :--- |
| **认证** | `POST /auth/register` | 注册新用户（Argon2id 加密）并签发 JWT |
| | `POST /auth/login` | 用户名/邮箱登录，返回 JWT + 用户信息 |
| | `GET /auth/me` | 获取当前登录用户信息 |
| **试卷 & 自主组卷** | `GET /papers` | 列表查询（支持 `paper_type=official\|custom`、`exam_type`、`year`、关键词、分页；附带当前用户作答次数与最高分） |
| | `GET /papers/{id}` | 获取试卷完整结构（含各 `section_key` 下的题组摘要与题数） |
| | `POST /papers/custom` | **手动自主组卷**：传入 `title`, `exam_type`, `time_limit_sec`, `is_public`, `items: [{ group_id, section_key, sort_order }]`，后端自动校验题组存在、去重并重算 `start_no` |
| | `POST /papers/custom/generate` | **智能一键组卷**：传入 `exam_type`, `template`（`standard_cet` 标准全卷 / `reading_focus` 阅读冲刺 / `listening_focus` 听力特训 / `custom_quota` 自定义各题型数量）、`year_range`、`exclude_done`（排除已做题组），服务端随机抽题生成并保存 |
| | `PUT /papers/custom/{id}` | 修改个人自组卷标题、时限、题组顺序 |
| | `DELETE /papers/custom/{id}` | 删除个人自组卷（校验 `created_by == auth_user.id`） |
| **题库（分题练习）** | `GET /groups` | 多维筛选题组：`exam_type`, `group_type`, `sub_category`, `year_from`, `year_to`, `keyword`（走 `idx_qg_fts` 全文索引）, `drill_filter`（`all\|undone\|wrong\|bookmarked`）, 分页 |
| | `GET /groups/{id}` | 预览题组元信息（不含答案，除非带历史作答回顾） |
| | `GET /groups/facets` | 返回筛选器可选维度（各题型/子分类/年份计数） |
| **练习会话（核心）** | `POST /sessions` | 创建练习会话：支持 `mode=full_paper`（传 `paper_id`）、`mode=custom_paper`（传 `paper_id`）、`mode=group_drill`（传 `group_ids[]`）；自动生成 `practice_session_items` 并返回完整作答视图（**作答中严格隐藏 `correct_answer` 与 `transcript`**） |
| | `GET /sessions` | 查询个人练习历史（支持按 `mode`/`status`/`exam_type` 筛选，便于继续未完成会话） |
| | `GET /sessions/{id}` | 获取会话详情（`in_progress` 返回已存草稿与计时；`submitted` 返回答案对照、听力原文、得分快照） |
| | `PUT /sessions/{id}/answers` | 批量/单题自动保存答案（`UPSERT` `user_answers`），同时更新 `practice_sessions.elapsed_sec` 与 `practice_session_items` 状态/用时 |
| | `POST /sessions/{id}/submit` | **交卷与自动判分**：事务内对全部客观题判分、按 CET 权重折算 `objective_score` 与 `scaled_score`（710分制）、生成 `section_scores` JSONB 快照、**原子 UPSERT `user_question_stats`**（答错自动置 `is_in_wrong_book = true`，重做答对记录 `last_is_correct = true`） |
| | `PATCH /sessions/{id}/answers/{answer_id}/self-grade` | 主观题（写作/翻译）提交后手动自评打分（0–106.5）与评语，并重新汇总会话 `scaled_score` |
| | `POST /sessions/{id}/abandon` | 放弃进行中的会话 |
| **错题本与收藏** | `GET /review/questions` | 查询错题本（`tab=wrong`）或收藏夹（`tab=bookmarked`），支持按 `exam_type`/`group_type` 筛选，返回题目、原题组上下文、错题次数与个人笔记 |
| | `PATCH /review/questions/{question_id}` | 更新单题状态：移出错题本（`is_in_wrong_book`）、切换收藏（`is_bookmarked`）、保存笔记（`user_note`） |
| | `POST /review/drill` | **错题一键重练**：从错题本勾选或随机抽取题组，直接创建一个 `group_drill` 练习会话 |
| **学习统计看板** | `GET /analytics/overview` | 累计刷题套数/题数、总客观题正确率、平均 710 估分、总练习时长、待复习错题数 |
| | `GET /analytics/trends` | 近期整卷/模考 710 分制估分趋势与每日刷题量 |
| | `GET /analytics/weakness` | 按 6 大题型 + 听力子分类统计正确率、平均耗时与错题占比 |
| **音频流媒体** | `GET /audio/{asset_id}` | 读取 `DATA_DIR/{storage_path}` 返回本地 `.m4a`（实测已 `faststart`，`moov` 前置），通过 `actix_files::NamedFile` 自动支持 `Accept-Ranges: bytes`、`206 Partial Content` 拖动跳转与 `Cache-Control: immutable`；若配置 `AUDIO_PUBLIC_BASE_URL`，接口直接返回对应 CDN/对象存储 URL，前端零改动 |

#### 710 分制动态计分逻辑 (`backend/src/services/scoring.rs`)
严格遵循全国大学英语四、六级官方分值权重：
- **听力（35%，248.5 分）**：Section A/B 每题 `7.1` 分（15 题），Section C 每题 `14.2` 分（10 题）
- **阅读（35%，248.5 分）**：选词填空每题 `3.55` 分（10 题），长篇阅读每题 `7.1` 分（10 题），仔细阅读每题 `14.2` 分（10 题）
- **写作（15%，106.5 分）** & **翻译（15%，106.5 分）**：未自评时 `objective_score` 仅计客观题，`scaled_score` 依据客观题得分率按 CET 常模区间折算估分；用户完成写作/翻译自评后，精确叠加主观题分数。
- 对于残缺卷（如 2023-03 四级第 3 套）或自主组卷，按该卷实际包含题目的 `sum(weight)` 作为满分基准计算百分制正确率与等效 710 估分，并在 `section_scores` JSONB 中明示各板块得分与满分。

---

### 4. 前端工程架构 (`frontend/`)

使用官方 Vue 脚手架初始化，全程使用 **`pnpm`** 管理依赖与脚本（不手写前端基础工程文件）：
```bash
pnpm create vue@latest frontend -- --ts --router --pinia
cd frontend
pnpm install
pnpm add element-plus @element-plus/icons-vue axios echarts
pnpm add -D tailwindcss @tailwindcss/vite
```

技术栈：Vite + Vue 3 (`<script setup lang="ts">`) + Pinia + Vue Router 4 + Element Plus + Tailwind CSS v4 + ECharts。

```text
frontend/
├── index.html
├── package.json
├── vite.config.ts                 # /api 代理至 Rust 后端 (localhost:8080)
├── tsconfig.json
└── src/
    ├── main.ts
    ├── App.vue
    ├── styles/
    │   └── main.css               # Tailwind 指令 + 学术专注风主题变量 + Element Plus 变量覆盖
    ├── types/                     # 与后端 DTO 严格对齐的 TS 类型定义
    │   ├── auth.ts
    │   ├── paper.ts
    │   ├── group.ts
    │   ├── practice.ts
    │   ├── review.ts
    │   └── analytics.ts
    ├── api/                       # Axios 实例 + 按领域拆分的接口模块
    │   ├── client.ts              # JWT 请求头注入、401 跳转、ElMessage 错误统一提示
    │   ├── auth.ts
    │   ├── papers.ts
    │   ├── groups.ts
    │   ├── practice.ts
    │   ├── review.ts
    │   └── analytics.ts
    ├── stores/
    │   ├── auth.ts                # Token 持久化、用户信息、演示账号一键登录
    │   ├── practice.ts            # 当前会话状态、本地答案草稿、防抖自动保存、计时器管理
    │   └── builder.ts             # 自主组卷“选题篮”状态（跨筛选页保留、排序、配额统计）
    ├── router/
    │   └── index.ts               # 路由表与登录导航守卫
    ├── layouts/
    │   ├── MainLayout.vue         # 顶部导航栏 + 侧边栏（大厅/真题/分题/组卷/错题/看板）
    │   └── ExamLayout.vue         # 沉浸式无干扰答题布局（顶部倒计时、进度条、答题卡按钮、交卷）
    ├── components/
    │   ├── audio/
    │   │   └── ListeningPlayer.vue    # 精听核心组件：Range进度条、题组区间锁定、段落/题目跳转、0.75x-1.5x倍速、AB复读、原文同步高亮
    │   ├── practice/
    │   │   ├── WritingGroup.vue       # 写作题：题干 + 富文本/纯文本写作区 + 实时英文词数统计 + 自评面板
    │   │   ├── ListeningGroup.vue     # 听力题：内嵌 ListeningPlayer + 四选一选项 + 交卷后展开可点击原文
    │   │   ├── BankedClozeGroup.vue   # 选词填空：正文动态渲染 {{编号}} 交互空位 + 吸顶 A-O 词库（已选标记）
    │   │   ├── LongReadingGroup.vue   # 长篇阅读：左右独立滚动分栏（左 A-N 段落带高亮定位，右 10 条陈述句匹配）
    │   │   ├── CarefulReadingGroup.vue# 仔细阅读：左右独立滚动分栏（左原文，右 5 道单选题）
    │   │   ├── TranslationGroup.vue   # 翻译题：中文原段 + 译文编辑区 + 字数统计 + 自评面板
    │   │   └── AnswerSheetDrawer.vue  # 右侧/抽屉式全局答题卡（已答/未答/存疑标记/快速跳转）
    │   └── charts/
    │       ├── ScoreTrendChart.vue    # 710 分制估分趋势折线图
    │       └── WeaknessChart.vue      # 各题型正确率横向柱状图/雷达图
    └── views/
        ├── AuthView.vue               # 登录 / 注册 + 「一键填充演示账号」
        ├── DashboardView.vue          # 学习数据统计看板 + 继续上次未完成练习
        ├── PapersView.vue             # 整卷真题库（CET-4/6 切换、年份分组、开始模考/练习）
        ├── GroupDrillView.vue         # 分题专项练习大厅（多维筛选、勾选题组开始刷题）
        ├── CustomBuilderView.vue      # 自主组卷工坊（手动选题排序 + 一键智能模板组卷 + 我的组卷列表）
        ├── PracticeSessionView.vue    # 统一答题工作台（无缝承载整卷/分题/自组卷三种模式）
        ├── PracticeReportView.vue     # 交卷报告与逐题精析（710估分、板块得分、原文精听、错题/收藏/笔记、主观题自评）
        └── ReviewBookView.vue         # 错题本、收藏夹与个人笔记管理 + 一键错题重练
```

#### 关键交互亮点设计
1. **听力精听播放器 (`ListeningPlayer.vue`)**：
   - **模考模式**：按原卷播放，限制单次播放并隐藏原文。
   - **练习/复盘模式**：自动将音频区间锚定到本题组的 `[audio_start_sec, audio_end_sec]`；支持点击任意 `transcript` 段落或题目旁的播放图标精确跳转（基于 `paragraph_ranges` / `question_ranges`）；支持设置 A/B 点循环复读与 `0.75x / 1.0x / 1.25x / 1.5x` 倍速，播放时实时高亮当前朗读段落。
2. **选词填空动态题号与词库联动 (`BankedClozeGroup.vue`)**：
   - 正则解析 `masked_text` 中的 `{{26}}` 占位符，按当前会话该题组的 `start_no + order_in_group - 1` 动态渲染为可点击填空胶囊（确保自主组卷重新编号时题号完全一致）。
   - 选中空位后点击右侧/底部 A–O 词库即可填入；已使用的单词在词库中显示淡化与对应题号角标，防误重复选词。
3. **长篇阅读 & 仔细阅读分栏沉浸体验**：
   - 采用 CSS Grid 左右双栏独立滚动（桌面端 55% / 45%，移动端自动切换标签页），阅读正文不随答题滚动丢失上下文。

---

## Phased Execution Roadmap

1. **阶段一：数据导入脚本与后端骨架**
   - 编写 `scripts/import_data.py`（支持 `--dry-run` 预演与幂等导入），完成 `data/` 中 152 套真题、152 份 `.m4a` 音频元数据及 1,598 个去重题组入库。
   - 使用官方脚手架 `cargo new backend` + `cargo add` 初始化后端工程，构建 `config.rs`、`error.rs`（`thiserror` + `anyhow`）、`db.rs` 与完整 12 个 SeaORM 实体文件（精确对齐 `001_init.sql`）。
2. **阶段二：认证、试卷、题库与自主组卷 API**
   - 实现 JWT + Argon2id 认证模块与 `AuthUser` Extractor。
   - 实现官卷查询、题库多维筛选（含 PostgreSQL 全文索引与未做/错题过滤）、手动自主组卷 CRUD 与智能随机组卷接口，以及音频 `206 Partial Content` 流式接口。
3. **阶段三：练习会话、判分引擎、错题本与统计看板 API**
   - 实现三模式统一的会话创建、防抖自动保存、交卷事务（客观题判分 + 710 动态折算 + `user_question_stats` 原子更新）、主观题自评、错题本/收藏/笔记 CRUD 与学习统计聚合接口。
   - 编写后端单元测试（计分引擎、错误映射、`content_hash` 去重）与 API 集成检查。
4. **阶段四：前端工程初始化与核心大厅页面**
   - 使用官方脚手架 `pnpm create vue@latest frontend -- --ts --router --pinia` 初始化项目，并通过 `pnpm add` 接入 Element Plus、Tailwind CSS v4、Axios、ECharts。
   - 完成登录注册页、主布局、整卷真题库、分题练习大厅、自主组卷工坊（手动选题篮 + 智能模板生成）。
5. **阶段五：沉浸式答题工作台与精听/复盘体验**
   - 完成 6 大题型组件、`ListeningPlayer.vue` 精听增强、全局答题卡、自动保存与倒计时。
   - 完成交卷成绩报告页、逐题精析、主观题自评、错题本/收藏夹管理与数据统计看板。
6. **阶段六：端到端联调与全链路验收**
   - 启动前后端服务与真实 PostgreSQL 数据，验证全链路核心流程与边界用例，产出最终 Walkthrough。

---

## Verification Plan

### Automated Tests
1. **后端编译与单元/集成测试**：
   - `cargo check --workspace` / `cargo clippy --all-targets`（零错误、无明显警告）
   - `cargo test`：
     - `scoring::tests`：验证标准 55 题卷、缺仔细阅读卷（2023-03 四级第 3 套）、自主组卷、主观题自评后的 710 分制估分准确性。
     - `error::tests`：验证 `AppError` 各类变体与 `anyhow::Error` 转换后的 HTTP 状态码、脱敏 JSON 格式及唯一约束 409 映射。
     - 导入脚本幂等性验证：执行 `python scripts/import_data.py --data-dir ./data --dry-run` 校验解析无异常；连续执行两次正式导入，核对 `papers=152`、`audio_assets=152`、`question_groups=1598` 数量不变且无报错。
2. **前端类型检查与构建**：
   - `pnpm run type-check`（`vue-tsc --noEmit`）
   - `pnpm run build`（Vite 生产构建通过）

### Manual Verification
使用真实浏览器完成以下端到端人工/自动化走查：
1. **账号与认证**：使用演示账号登录及注册新账号，验证刷新页面保持登录态、未登录访问受保护路由跳转登录页。
2. **整卷练习**：选择 1 套 CET-4 真题开启模考，测试写作字数统计与草稿自动保存、听力音频播放与进度拖动（核验 Network 返回 `206 Partial Content`）、选词填空词库联动、长篇阅读左右分栏、交卷自动判分与 710 估分报告、主观题自评更新总分。
3. **听力精听复盘**：在报告页/练习模式切换听力原文显隐、点击段落与题目时间轴跳转、测试倍速与 AB 复读循环。
4. **分题练习**：按「CET-6 + 讲座」或「未做题组」筛选并开启分题练习，核对仅播放本题组音频区间。
5. **自主组卷**：分别测试「手动勾选跨年份题组并调整顺序保存」与「一键智能生成阅读冲刺卷」，发起作答并验证重新编号准确。
6. **错题本与看板**：核对交卷答错题目自动进入错题本、支持收藏与记笔记、发起「错题一键重练」，并在数据看板验证统计数字与趋势图实时刷新。
