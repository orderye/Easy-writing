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

## 安全

- 不接触用户真实数据库 / 真实 WebDAV 目录；测试一律用系统临时目录。
- 不把 API Key、WebDAV 密码、正文写入日志或文档。