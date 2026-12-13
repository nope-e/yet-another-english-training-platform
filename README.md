# Yet Another English Training Platform (YAET)

面向全国大学英语四、六级（CET-4 / CET-6）的全栈真题练习平台，支持**整卷练习**、**分题专项练习**与**自主组卷练习**。

## 技术栈

- **后端（项目根目录）**：Rust + Actix-web 4 + SeaORM 1.1 + `thiserror` + `anyhow` + Argon2id + JWT
- **前端（`frontend/`）**：Vue 3 + TypeScript + Vite + Pinia + Vue Router + Element Plus + Tailwind CSS v4 + ECharts（`pnpm` 管理）
- **数据库**：PostgreSQL 14+（见 [001_init.sql](./001_init.sql)）
- **数据导入（`scripts/`）**：Python 3.12 幂等导入脚本（`scripts/import_data.py`），真题与音频通过 `data/` Git Submodule（`cet-exam-data`）解耦管理

## 核心功能

1. **整卷练习 (`full_paper`)**：2015–2026 年四六级历年完整套卷，支持限时模考与自由练习、草稿自动保存、全局答题卡与交卷 710 分制动态估分。
2. **分题专项 (`group_drill`)**：支持按级别、六大题型、听力子分类（短篇新闻/长对话/听力篇章/讲座）、年份、做题状态（未做/已做/错题/收藏）与关键词筛选，单练或多选连刷。
3. **自主组卷 (`custom_paper`)**：
   - **智能一键组卷**：标准全卷 / 阅读冲刺 / 听力特训 / 自定义各题型配额，支持年份区间与排除已做题组。
   - **手动选题篮**：从题库任意挑选题组、自由排序、设定时限与保存复练。
4. **听力精听增强**：基于 `faststart .m4a` + HTTP `206 Partial Content` Range 流式播放，支持题组片段锁定、段落/题目级时间轴点击跳转、原文同步高亮、倍速与 AB 复读；可通过 `AUDIO_PUBLIC_BASE_URL` 无缝切换至对象存储 / CDN。
5. **错题本、收藏夹、笔记与学习数据看板**：答错自动进入错题本、一键错题重练、主观题（写作/翻译）自评打分联动更新 710 估分，以及 710 估分趋势与题型正确率诊断图表。

## 快速开始

### 1. 拉取数据子模块

```bash
git submodule update --init --recursive
```

### 2. 配置环境变量并执行 SeaORM 数据库迁移

```bash
cp .env.example .env
# 编辑 .env 中的 DATABASE_URL（指向你在 PostgreSQL 中建好的空库，如 cet_platform）与 JWT_SECRET

# 方式 A：通过 SeaORM Migration CLI 手动执行迁移（推荐用于生产/脚本流程）
cargo run -p migration -- up
# 查看迁移状态 / 回滚 / 重置：
cargo run -p migration -- status
cargo run -p migration -- down

# 方式 B：直接启动后端 cargo run，也会在 AUTO_MIGRATE=true 时自动执行迁移
```

### 3. 导入真题数据

```bash
pip install -r scripts/requirements.txt
# 可先预演校验：
python scripts/import_data.py --data-dir ./data --dry-run
# 正式幂等导入：
python scripts/import_data.py --data-dir ./data
```

### 4. 启动后端与前端

```bash
# 终端 1：启动 Rust 后端（默认监听 http://127.0.0.1:8080，自动初始化演示账号 demo / demo123456）
cargo run

# 终端 2：启动 Vue 3 前端（默认监听 http://localhost:5173，自动代理 /api 至 8080）
cd frontend
pnpm install
pnpm dev
```
