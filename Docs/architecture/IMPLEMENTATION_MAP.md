# 实现地图：做什么，用哪个

> 接需求前先查这张表。**已有标准实现就复用，不要另写一份**。
> 每条都注明唯一入口、调用方式、以及机器检查在哪里。
> 最后核对：2026-12-01（分支 `chore/architecture-entropy`）。

---

## 1. 正文与字数

| 需求 | 唯一实现 | 说明 |
|---|---|---|
| 统计正文字数 | `src-tauri/src/text_metrics.rs`：`tiptap_char_count` / `tiptap_json_char_count` / `plain_char_count` | 与编辑器 `CharacterCount.characters()` 同口径：文本字符 + 叶节点，不插块分隔符。**禁止**再写 `chars().filter(!whitespace).count()` |
| 导入正文落库格式 | `src-tauri/src/import/common.rs::paragraphs_to_tiptap_json` | `chapter.content` 必须是 Tiptap JSON `{"type":"doc",...}`；禁止写 HTML |
| 读历史 HTML 正文 | `js/src/content-codec.js::decode_editor_content` + `js/src/tiptap-bridge.js` | JSON 解析失败按 HTML 交给 Tiptap，下次保存自然迁移；装载后以编辑器字数覆盖 DB 旧口径 |
| 替换正文文本节点 | `src-tauri/src/replace.rs::replace_in_chapter` | 只在 JSON 文本节点上改，保留 marks/图片；字数复用 `text_metrics` |
| 导出正文 | `src-tauri/src/export/doc.rs::parse_chapter` + `txt/docx/epub` | 禁止在导出器里自己数字数 |
| 弹层外壳 | `frontend/src/components/common/modal.rs::ModalShell` | 统一遮罩、Esc、点击遮罩、`role=dialog`；业务弹层不得再写 `fixed inset-0` |
| 资产路径规范化 | `js/src/asset-path.js` + `frontend/src/bridge/asset.rs` inline_js | 两份实现共用 `tests/fixtures/asset_paths.json`，跨语言测试保证一致 |

**检查**：`src-tauri/tests/architecture_guards.rs`（第二套字数算法会红）、`import_content_format.rs`、`tests/frontend/editor_content_compat.test.js`。

---

## 2. 设定写入与词库

| 需求 | 唯一实现 | 说明 |
|---|---|---|
| 保存/更新世界观、角色、剧情 | `src-tauri/src/db/setting_tx.rs::save_*_with_reason` | 原子写业务表 + `setting_change` 留档；**手动、AI 提炼、同人合并都走这里** |
| 删除设定 | `src-tauri/src/db/settings.rs::delete_*` | 软删除 + 清理该来源词条 + 重新同步共享别名 |
| 判定词条是否入池 | `src-tauri/src/db/lexicon.rs::is_indexable_term` | 角色 20 / 剧情 25 / 世界观 30 / 语料 8 / 自定义 40；至少 2 字 |
| 共享词条分类 | `db/lexicon.rs::category_priority` | `character > plot > worldview > custom > corpus`；低优先级不覆盖高优先级 |
| 批量导入词条 | `commands::import_lexicon_terms` | 返回 `LexiconImportResult`，跳过项带原因，前端必须展示 |
| 写入词条 | `db/lexicon.rs::index_setting_terms`（设定）或 `upsert_lexicon_term`（显式用户操作） | 设定保存的副作用已下沉到 `setting_tx`；命令层不得再写 |
| 语料扫描 | `db/lexicon.rs::scan_and_extract_corpus_terms` | 只补新词，不把已有角色/设定词条降级为 `corpus` |
| 角色别名解析 | `src-tauri/src/db/setting_view.rs::parse_aliases` | 上下文装配、词库、提炼去重共用 |

**检查**：`src-tauri/tests/lexicon_indexing.rs`（含「upsert 只允许出现在 lexicon.rs / commands/mod.rs」的源码扫描）。

---

## 3. 章节、卷与回收站

| 需求 | 唯一实现 | 说明 |
|---|---|---|
| 切章 | `frontend/src/components/structure_panel/chapter_list.rs::request_switch_chapter` → `do_switch_chapter` | 负责未保存拦截、读取期间锁编辑器、pending 回放、同步 `current_volume`。所有跳章入口（大纲、导入、搜索、历史版本回退、上一/下一章）必须走它 |
| 标记正文已改 | `frontend/src/state/mod.rs::AppContext::mark_editor_dirty` | 同时自增 `edit_seq`、置 `dirty`、刷新字数；禁止只置 dirty |
| 保存章节 | `frontend/src/components/structure_panel/save_button.rs::perform_save_async` | 已含编辑器挂载检查、空文档覆盖保护、保存后同步 `chapters_map` 字数 |
| 排序卷/章 | `db/volume.rs::reorder_volumes` / `db/chapter.rs::reorder_chapters` | 已包 savepoint，失败保持原顺序 |
| 删除卷/作品 | `db/volume.rs::delete_volume` / `db/trash.rs::soft_delete_novel` | 级联软删除，整组原子 |
| 恢复回收站 | `db/trash.rs::restore_trash_item` | 只恢复「同一时刻被同一次删除」的父子记录，不复活早先单独删除的内容 |
| 彻底删除 | `db/trash.rs::purge_trash_item` / `empty_trash` | 已用事务 |

**检查**：`src-tauri/tests/transaction_atomicity.rs`、`novel_trash.rs`、`tests/frontend/data_safety_contract.test.js`。

---

## 4. IPC 与前后端类型

| 需求 | 唯一实现 | 说明 |
|---|---|---|
| 前端调用后端 | `frontend/src/tauri_api/mod.rs::invoke_cmd` / `invoke_no_args` | 命令名与参数键用 builder 写在一处；禁止直接调 `__TAURI__.invoke` |
| 命令声明 | `src-tauri/src/commands/**/*.rs`，每个都必须 `#[tauri::command(rename_all = "snake_case")]` | 新增命令模块自动被扫描，不需要改测试文件清单 |
| 命令注册 | `src-tauri/src/lib.rs::generate_handler!` | 定义与注册必须一一对应 |
| 前后端共享结构 | `shared-types/src/lib.rs` | 返回给前端的结果类型放这里；禁止前端本地再定义一份 |
| 提炼结果 | `shared_types::{ExtractionOutcome, AgentFailure, ExtractionFailureKind}` | 后端 `agent::outcome` 只 re-export；失败提示用 `summarize()` |

**检查**：`src-tauri/tests/ipc_argcase.rs`（自动扫目录 + snake_case）、`ipc_command_inventory.rs`（前后端命令 + 注册表双向比对）、`command_key_sweep.rs`、`architecture_guards.rs::shared_type_names_are_not_redefined_in_frontend`（前后端重名结构体）。

---

## 5. 备份、恢复与清单

| 需求 | 唯一实现 | 说明 |
|---|---|---|
| 清单结构 | `src-tauri/src/sync/manifest.rs::BackupManifest` | 清单是不可信输入；表名走白名单 |
| 计入完整性校验的表 | `manifest.rs::COUNTED_TABLES` | 新增迁移表必须二选一：加入这里，或写入 `EXCLUDED_FROM_COUNTS` 并给理由 |
| 保留策略 | `src-tauri/src/sync/retention.rs::plan_retention` | 新备份未验证通过时不删；只处理 `backup_*.db.gz` |
| 恢复 | `src-tauri/src/sync/restore.rs` | 先预检、再确认、再覆盖；失败回滚；本地设置按白名单保留 |

**检查**：`manifest.rs` 内 `every_migration_table_is_explicitly_classified`、`backup_integrity.rs`、`restore_safety.rs`。

---

## 6. 设置项与错误码

| 需求 | 现状 | 注意 |
|---|---|---|
| 读写 `app_setting` | `shared-types/src/settings_keys.rs` 的键常量；`db/app_setting.rs`；前端 `components/config/app_settings.rs` | 前后端统一用常量。新增键必须加入 `ALL_KEYS`，护栏 `settings_keys_guard` 会扫描裸字符串 |
| 切换主题 | `frontend/src/theme.rs` | `apply_theme` 只应用；`set_theme` 应用并持久化；`cycle_theme` 是快速切换唯一顺序。禁止各页面再手写 `set_app_setting(THEME)` |
| 本地设置恢复保留 | `sync/restore.rs` + `settings_keys::LOCAL_ONLY_KEYS` | 所有 `app_setting` 都属于本机偏好，远端恢复后保留本机值 |
| 凭据缺失 | `src-tauri/src/keys.rs`，错误码 `KEY_MISSING:` | 调用 AI / WebDAV 前预检；不要新写自由文本错误 |

> 设置键收敛是**待确认项**（见任务池 #7）：需要决定是否统一常量 + 跨语言校验。
> 在那之前，新增设置键至少要前后端同名并补一条契约测试。

---

## 7. 新增东西时的最短路径

- **新增 Tauri 命令**：在 `commands/` 下加函数 → 加 `rename_all = "snake_case"` → 注册进 `lib.rs` → 前端用 `invoke_cmd` → 跑 `ipc_argcase` / `ipc_command_inventory` / `command_key_sweep`。
- **新增数据库表**：迁移四步（SQL / `init_db` / `BASELINE_VERSION` / `migration_ladder`）→ 在 `COUNTED_TABLES` 或 `EXCLUDED_FROM_COUNTS` 二选一 → 更新《实施计划》§五。
- **新增设定类写入**：只加 `setting_tx::save_*_with_reason`，词库联动自动发生；不要改 `commands/` 去手写 upsert。
- **新增导入格式**：产出 `ImportChapterPreview.content` 时用 `paragraphs_to_tiptap_json`，`word_count` 用 `text_metrics::plain_char_count`。
- **新增前端测试**：放进 `tests/frontend/*.test.js` 即可，`node --test tests/frontend` 会自动发现。

---

## 8. 明确不做 / 暂缓

| 项 | 原因 |
|---|---|
| 前端 24 个模态抽公共 `Modal` | 只是重复，没有语义走样；属于 UI 重构 |
| 资产路径安全跨语言合并 | JS/Rust 无法共享实现；已有专项测试钉边界 |
| 命令层 `pool.get().map_err()` 样板 | 纯样板，改动面太大 |
| OpenAI / Anthropic 客户端合并 | 协议语义不同，只共享 SSE 行缓冲 |
| 备份清单新增表计数 | 会破坏旧清单兼容，需单独决策清单版本 |
