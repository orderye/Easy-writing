# AGENTS.md

本仓库是 Easy-writing：Tauri 2 + Leptos WASM 前端 + SQLite + Tiptap 的中长篇小说写作应用。

## 领域约束

- `chapter.content` 只能是 Tiptap JSON；导入用 `paragraphs_to_tiptap_json`，不要写 HTML。
- 字数只能用 `src-tauri/src/text_metrics.rs`；禁止另写 `chars().filter(!whitespace).count()`。
- 设定写入只能走 `db::setting_tx::save_*_with_reason`；词库联动已在那里。
- 每个 Tauri 命令必须 `#[tauri::command(rename_all = "snake_case")]`，并注册进 `lib.rs::generate_handler!`。
- 返回给前端的结构放 `shared-types/`；不要前后端各定义一份同名结构。
- 多语句写入（排序、级联删除/恢复）必须包 `setting_tx::with_savepoint`。
- 新增数据库表必须同时更新迁移、`BASELINE_VERSION`、`migration_ladder`，并在 `manifest.rs` 的 `COUNTED_TABLES` / `EXCLUDED_FROM_COUNTS` 二选一。

## 版本号规范

- 对外版本与发布 tag 统一采用 `yy.xxxx.q`（例如 `26.1228.a`）：
  - `yy`：两位公历年份（2026 年为 `26`）。
  - `xxxx`：四位月日（12 月 28 日为 `1228`）。
  - `q`：当日构建序号字母（第 1 版 `a`，第 2 版 `b`，依次递增 `a`–`z`）。
- 由于 Cargo / npm / Tauri 严格校验 SemVer 2.0.0（第三段须为数字），`package.json`、`src-tauri/Cargo.toml`、`frontend/Cargo.toml`、`shared-types/Cargo.toml`、`src-tauri/tauri.conf.json` 及 `Cargo.lock` 统一映射为 `yy.xxxx.0-q`（例如 `26.1228.0-a`），对外 tag 与发布说明使用 `v26.1228.a`。
- 发版前运行 `node scripts/check-version.mjs --tag v<yy.xxxx.q>` 校验一致性。

## Git 提交规范

- 每次 `git commit` 必须包含**标题行（Subject）和正文（Body）**，禁止只写单行标题：
  - 标题行：`<type>(<scope>): <简明摘要>`。
  - 正文：与标题行空一行，简明说明改动原因（Why）、具体内容（What）以及验证方式或影响范围（如涉及数据库迁移、破坏性变更或 CI 修复需明确标注）。

## 安全

- 不接触用户真实数据库 / 真实 WebDAV 目录；测试一律用系统临时目录。
- 不把 API Key、WebDAV 密码、正文写入日志或文档。