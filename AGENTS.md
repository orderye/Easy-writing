# AGENTS.md

本仓库是 **Easy-writing · 中长篇小说工作台**：Tauri 2（Rust 后端 `src-tauri/` + Leptos WASM 前端 `frontend/`）+ SQLite + Tiptap。

## 接需求前先读

1. **[Docs/architecture/IMPLEMENTATION_MAP.md](Docs/architecture/IMPLEMENTATION_MAP.md)** —— 「做什么用哪个」的权威实现表。
2. [Docs/architecture/ARCHITECTURE_DECISIONS.md](Docs/architecture/ARCHITECTURE_DECISIONS.md) —— 为什么这样分层、哪些方案被拒绝。
3. [Docs/current-state-map.md](Docs/current-state-map.md) —— 数据库表、命令与模块的现状（注意其中的历史数字可能过期，以源码与机器检查为准）。

**规则：表里已有标准实现就复用。不要另写一份；不要在命令层重复写 `setting_tx` 已经负责的副作用。**

## 硬约束（违反会被测试/CI 拦住）

- `chapter.content` 只能是 Tiptap JSON。导入用 `paragraphs_to_tiptap_json`，不要写 HTML。
- 字数只能用 `src-tauri/src/text_metrics.rs`。禁止另写 `chars().filter(!whitespace).count()`。
- 设定写入只能走 `db::setting_tx::save_*_with_reason`；词库联动已在那里，不要在 `commands/` 手写 upsert。
- 每个 Tauri 命令必须 `#[tauri::command(rename_all = "snake_case")]`，并注册进 `lib.rs::generate_handler!`。
- 返回给前端的结构放 `shared-types/`；不要让前后端各定义一份同名结构。
- 多语句写入（排序、级联删除/恢复）必须包 `setting_tx::with_savepoint`。
- 新增数据库表必须同时更新迁移、`BASELINE_VERSION`、`migration_ladder`，并在 `manifest.rs` 的 `COUNTED_TABLES` / `EXCLUDED_FROM_COUNTS` 二选一。
- 新增前端测试放 `tests/frontend/*.test.js` 即可，`node --test tests/frontend` 自动发现。

## 验证命令

```bash
pnpm test:frontend
pnpm test:scripts
cargo test -p easy-writing-core -p easy-writing-frontend -p shared-types
cargo check --target wasm32-unknown-unknown -p easy-writing-frontend
cargo clippy --workspace --all-targets -- -D warnings
node scripts/check-version.mjs
node scripts/check-docs-schema.mjs
```

## 安全

- 不接触用户真实数据库 / 真实 WebDAV 目录；测试一律用系统临时目录。
- 不把 API Key、WebDAV 密码、正文写入日志或文档。
- 恢复类改动必须先预检、失败能回滚，不得把失败吞成成功。
