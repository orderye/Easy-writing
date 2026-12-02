# 架构熵治理 · 前后对比与 bug 清单

> 分支：`chore/architecture-entropy`（`main@8f5ab80` 起 6 个提交）
> 日期：2026-12-01
> 配套：[任务池](./ARCHITECTURE_TASK_POOL.md) · [ADR](./ARCHITECTURE_DECISIONS.md) · [实现地图](./IMPLEMENTATION_MAP.md)

## 一、前后对比

| 概念 | 治理前（份数 / 走样） | 现在用哪一份 | 机器检查 | 看得见的变化 |
|---|---|---|---|---|
| 导入正文格式 | 2 种：TXT/EPUB 写 `<p>` HTML，编辑器/导出/替换按 Tiptap JSON | `import/common.rs::paragraphs_to_tiptap_json` | `architecture_guards::import_content_is_always_tiptap_json`、`import_content_format` | **导入的章节不再打开是空白**；导出不再标 `degraded`；批量替换不再跳过 |
| 历史 HTML 兼容 | 桥接 `JSON.parse` 失败 → 空文档 | `js/src/content-codec.js` + 桥接 fallback | `tests/frontend/editor_content_compat.test.js` | 旧数据可正常打开，保存一次自动迁移为 JSON |
| 字数 | 3 套：导入非空白、导出降级非空白、编辑器 Tiptap | `src-tauri/src/text_metrics.rs` | `architecture_guards::word_count_has_a_single_implementation` | 导入预览 / 导出摘要 / 状态栏同口径；段内空格不再被吞 |
| 设定写入后的词库 | 4 条路径：手动命令层有钩子、AI 提炼/合并无钩子、`save_plot` 无钩子、同步另一套 | `db/setting_tx.rs` 统一调用 `lexicon::index_setting_terms` | `lexicon_indexing`（含源码扫描） | AI 创建的角色/设定自动进入补全；剧情标题也进入 |
| 词库入池规则 | 4 套阈值：2–20 / 2–25 / 2–30 / 2–40 | `db/lexicon.rs::is_indexable_term` | `lexicon_indexing::term_length_limits...` | 同一条设定从任何入口进入结果一致 |
| 删除设定后的词条 | 不清理，删过的角色仍被补全 | `db/settings.rs::delete_*` + `remove_source_terms` + 重新同步 | `lexicon_indexing::deleting_*` | 删除后不再提示；共享别名不会被误删 |
| 语料扫描分类 | 会把角色/设定词条降级为 `corpus`，失败也计数 | `scan_and_extract_corpus_terms` 条件 upsert | `lexicon_indexing::corpus_scan_*` | 人工/角色词条权重不被覆盖，计数可信 |
| 提炼结果结构 | 2 份：后端 `agent::outcome` + 前端本地结构；章节栏还按 `Vec` 解析 | `shared-types::{ExtractionOutcome,...}` | Rust serde 形状测试 + 前端契约 | 章节栏提炼不再静默失败；鉴权失败会提示检查 Key |
| 命令模块扫描 | 手写 8 个文件 + 硬编码 122 条 | 递归扫描 `commands/**/*.rs` | `ipc_argcase` | 新增命令模块自动纳入 snake_case 检查 |
| 命令注册 | 人工核对「109/122 个无孤儿」 | `lib.rs::generate_handler!` 双向比对 | `ipc_command_inventory::every_backend_command_is_registered...` | 定义了但没注册会在测试里红 |
| 前端/脚本测试发现 | `package.json` 手写文件清单 | `node --test tests/frontend` / `tests/scripts` | 目录自动发现 | 新增测试文件不会漏跑 |
| 备份清单表集合 | `COUNTED_TABLES` 与迁移各自维护 | 同一常量 + `EXCLUDED_FROM_COUNTS` 显式分类 | `manifest::every_migration_table_is_explicitly_classified` | 新增表不分类会红；旧清单兼容不变 |
| 多语句写入 | 排序/级联逐条自动提交 | `setting_tx::with_savepoint` | `transaction_atomicity`（trigger 注入失败） | 中途失败保持原顺序 / 不半删 |
| 回收站恢复 | 恢复卷会复活该卷全部章；恢复章无条件复活卷 | 按同一次删除的时间戳恢复 | `transaction_atomicity::restoring_*` | 只恢复同批删除的内容，早先删除的不再被带回 |
| 工作区加载 | 读取失败 `unwrap_or_default` → 自动建卷建章 | 失败即停止并提示 | `data_safety_contract` | 瞬时故障不再往作品里塞空卷空章 |
| 保存 | 编辑器未挂载时读到空文档也照写 | 挂载检查 + 空文档双保险 | `data_safety_contract` | 不会把整章覆盖成空 |
| 切章 | 大纲/导入绕过未保存拦截；不更新当前卷 | `request_switch_chapter` 单一入口 | `data_safety_contract` | 所有入口都会拦截未保存；面包屑/新建章节卷正确 |
| 程序化改正文 | 只置 dirty、不增 `edit_seq` | `AppContext::mark_editor_dirty` | `data_safety_contract` | 保存期间的新输入不会被误判为已保存 |

## 二、发现的 bug

| ID | 影响 | 复现 | 修复 | 提交 |
|---|---|---|---|---|
| BUG-1 | AI 提炼/合并的设定不进词库 | 接受 AI 角色 → `list_lexicon` 无该角色 | 词库联动下沉 `setting_tx` | `f191039` |
| BUG-2 | 删过的角色仍被自动补全 | 建「张三」→ 删除 → 词库仍有 | 删除时按 `source_id` 清理并同步共享别名 | `f191039` |
| BUG-3 | 导入字数与编辑器不同，首次保存跳变 | 导入 `hello world` → 保存 → 总字数 +1 | 统一 `text_metrics` | `61b6026` |
| BUG-4 | 语料扫描把角色词条降级为 corpus、虚报数量 | 建「沈砚」→ 正文 4 次 → 同步 → category 变 corpus | 条件 upsert，只补新词 | `f191039` |
| BUG-5 | 新增表未计入备份清单时无任何报错 | 加一张表 → 清单仍能生成/校验 | 迁移表显式分类护栏 | `196e93f` |
| BUG-6 | 排序/级联中途失败留下半套数据 | 在第二条 UPDATE 注入失败 | savepoint | `08d01b8` |
| BUG-7 | 章节栏提炼永远不刷新、失败不可见 | 点提炼 → 候选不更新 | 统一 `ExtractionOutcome` | `4f74f83` |
| BUG-8 | 导入的章节打开是空白 | 导入 TXT/EPUB → 切到该章 | 导入 JSON + HTML 兼容 | `61b6026` |
| BUG-9 | 工作区读取失败自动建空卷空章 | 模拟 `list_volumes` 失败 | 失败即停止 | `2bef914` |
| BUG-10 | 编辑器未挂载保存会清空整章；大纲/导入绕开未保存拦截 | 启动竞态保存；未保存时从大纲跳章 | 保存保护 + 统一切章通道 | `2bef914` |

## 三、独立审查发现与处理

第 7 批由独立子 Agent 审查 `main...HEAD`，提出 8 条实质问题；本轮已处理：

| 审查项 | 处理 |
|---|---|
| 删除设定会带走用户 custom/corpus 词条与累计频率 | `upsert` 不再接管用户词条；删除时保留并恢复 custom/corpus 与 frequency |
| 重命名 / 删别名后旧词仍可补全 | 新增 `reindex_setting_terms`：删除该 source 不再拥有的旧词再写入 |
| 级联删除各写各的 `datetime('now')`，跨秒恢复失败 | 三条 UPDATE 共用一个时间戳；恢复用 `>=` 容忍老数据跨秒 |
| 工作区加载失败留下「新作品标题 + 旧正文」 | 失败时 `clear_workspace` 清空下游状态并锁编辑器 |
| 挂载状态下空文档保护永不触发 | 增加 `pending_editor_content` 检查：正文未回放禁止保存 |
| 无标题/全角缩进导入字数仍会跳变 | preview、plain、JSON 统一使用 trim 后的段落 |
| 恢复章节到仍隐藏的卷里「假成功」 | 卷删除晚于章时明确报错；同批/卷略早则一起恢复 |
| HTML 回退过宽、bundle 可能过期 | 仅 `<` 开头才按 HTML；CI 增加 `git diff --exit-code` 检查构建产物 |

审查未发现需要回滚的改动；上述修复均有对应回归测试。

## 四、故意违规验证（检查是否真的会红）

临时注入 4 类违规代码（不提交），逐一确认护栏会红，然后删除并重跑：

| 注入的违规 | 对应护栏 | 结果 |
|---|---|---|
| `bad_metric_drill.rs`：`chars().filter(\|ch\| !ch.is_whitespace()).count()` | `architecture_guards::word_count_has_a_single_implementation` | ❌ 失败：`发现第二套字数算法：["bad_metric_drill.rs"]` |
| `db/bad_lexicon_drill.rs`：命令层直接 `upsert_lexicon_term` | `lexicon_indexing::lexicon_upsert_is_confined_to_single_write_paths` | ❌ 失败：`词库写入绕过了 setting_tx` |
| `commands/bad_command_drill.rs`：`#[tauri::command]` 无 `rename_all` | `ipc_argcase::every_command_declares_snake_case` | ❌ 失败：`missing rename_all = "snake_case"` |
| 同上命令未注册进 `generate_handler!` | `ipc_command_inventory::every_backend_command_is_registered_and_vice_versa` | ❌ 失败：`命令已定义但没注册` |
| `migrations/V999__guard_drill.sql`：新增表未分类 | `manifest::every_migration_table_is_explicitly_classified` | ❌ 失败：`未计入 COUNTED_TABLES` |

删除注入文件后，同一组护栏全部通过（exit=0）。

## 五、Agent 实测（新会话，只出方案、不提交）

从最近的功能方向挑了 3 个典型需求，各开一个新会话，只给方案、不写代码。
检查点：是否找到并复用标准实现、是否提出平行实现、是否知道对应护栏。

| 需求 | 它找到的标准实现 | 结论 |
|---|---|---|
| 单章导出 Markdown | 复用 `export` 流水线与 `choose_export_file`/`export_novel`/`ExportWriter`，只加一种写出器；字数复用 `text_metrics`；不加新命令 | ✅ 正确。还主动提出「导出器不得自行解析 Tiptap」的新护栏 |
| 角色档案新增「生日」 | 复用 `setting_tx::save_character_with_reason`、`shared-types::Character`、迁移四步；明确不塞 `profile`、不另写 SQL；备份因 `character` 已计数无需改 | ✅ 正确 |
| 提炼结果面板 | 复用 `shared_types::{ExtractionOutcome, AgentFailure, ExtractionFailureKind}` 与 `summarize()/user_hint()/is_retryable()`；明确禁止前端本地结果结构；不加新命令 | ✅ 正确 |

**结论**：3/3 都使用了 `IMPLEMENTATION_MAP` 中的标准实现，没有提出平行实现；
其中 1 个还反推出了新的机器护栏建议，说明「实现表 + 护栏」的组合对 Agent 有效。
未发现需要补文档的误区。

## 六、待确认 / 记录不做

原「待确认」六项已在第二轮全部处理，见下一节。当前仅剩命令层样板
（`pool.get().map_err`）按「收益低于改动面」记录不做。

## 七、第二轮收口（剩余 6 项）

| 项 | 处理 | 机器检查 |
|---|---|---|
| 设置键常量 + 跨语言校验 | `shared-types/src/settings_keys.rs` 定义全部键；前后端引用常量；`settings_keys_guard` 扫描裸字符串 | `settings_keys_guard`（前端裸键、后端未登记键、重复键） |
| 保存状态 String → 枚举 | `frontend/src/save_state.rs::SaveStatus`；状态栏/按钮/切章/自动保存全部匹配枚举 | wasm 编译 + `save_state` 单测 |
| 备份清单纳入模板/聊天/统计 | `MANIFEST_VERSION=3`；`COUNTED_TABLES` +5 表；v1/v2 缺键只记 note，v3 缺键 fatal | `backup_integrity` 新增 3 例 |
| 恢复保留本机设置 | `LOCAL_ONLY_KEYS = ALL_KEYS`；恢复查询用参数化白名单 | `restore_safety::all_local_settings_are_preserved...` |
| Outline / Structure 双份信号 | 大纲直接读 `volumes_list` / `chapters_map`；编辑同步 `current_chapter`；`PolishButton` 改为 `Signal + on_adopt` | `tests/frontend/outline_ssot.test.js` |
| 24 个弹层 + 资产路径 | 全部改用 `ModalShell`（Esc/遮罩/aria）；Tiptap 资产规范化委托 `js/src/asset-path.js`，与 Rust inline_js 共用 fixture | `modal_shell.test.js`、`asset_path_parity.test.js` |

> 24 个弹层统计口径：源码中 24 处 `fixed inset-0` 根节点，迁移后只剩
> `components/common/modal.rs` 一处；业务文件均使用 `<ModalShell>`。


## 八、第三轮：A1–A4 + B1–B3

| 项 | 处理 | 检查 |
|---|---|---|
| A1 文档事实回填 | `current-state-map` / `目录架构` / `README` 更新为 122 命令、42 个 Rust 测试、19 个前端测试、6 个 CI job、Node ≥20、IPC 目录自动发现 | 人工核对源码计数 |
| A2 版本门禁补 `Cargo.lock` | `check-version.mjs` 增加 3 个内部 crate 版本；缺文件/不一致都失败；测试补 lock 落后用例 | `check_version.test.js` 10 例 |
| A3 key sweep 覆盖断言 | 新增 `EXEMPT_FROM_KEY_SWEEP` 与覆盖测试：注册命令必须进 cases 或写豁免原因 | `command_key_sweep` 2 例 |
| A4 迁移四步护栏 | 新增 `migration_inventory`：版本连续、每个 SQL 被 `include_str!`、`BASELINE_VERSION` 等于最大版本 | `migration_inventory` 2 例 |
| B1 主题单一写入口 | 新增 `frontend/src/theme.rs`：`apply_theme` / `set_theme` / `cycle_theme` / `THEME_OPTIONS`；偏好页、命令面板、快速切换统一使用；护眼 `sepia` 可从两处到达 | `theme_and_settings.test.js` |
| B2 设置保存失败可见 | 偏好页与保留策略不再 `let _ = write_setting`；收集失败并显示“未保存” | 同上 |
| B3 历史版本回退统一切章 | 回退后走 `do_switch_chapter`，同步 `current_volume` / 章节列表 / pending | 同上 |


## 九、B4–B7 与 C 类外部事项

| 项 | 处理 | 检查 |
|---|---|---|
| B4 旧 HTML 章节字数跳变 | `workspace` 装载成功后用 `tiptap::get_word_count()` 覆盖 DB 旧值；装载失败才回退 DB 值 | `data_safety_contract` |
| B5 导入词库静默丢弃 | 命令返回 `LexiconImportResult { imported, skipped }`；前端显示跳过条目与原因，不再静默关闭 | 前端契约 + 命令返回类型 |
| B6 词库分类 last-writer | 固定优先级：角色 > 剧情 > 世界观 > 自定义 > 语料；低优先级不覆盖高优先级，删除高优先级后 sync 回落 | `lexicon_indexing::shared_term_keeps_higher_priority...` |
| B7 Tiptap 同义 API | `insert_at_cursor` 折叠选区到末尾再插入；`replace_selection` 显式 `deleteSelection` 后插入 | `tiptap_api_semantics.test.js` |
| C 类外部事项 | 新增 `Docs/architecture/EXTERNAL_ACCEPTANCE.md`：签名/真机/截图/性能基线/商业 WebDAV/发版的可执行验收步骤与证据要求 | 需人工/证书/账号，代码仓库内无法闭环 |

> C 类事项没有被标成「已完成」：缺少证书、GUI、真实账号时，只能准备验收清单。

## 十、验证记录

- `pnpm test:frontend`：103/103
- `pnpm test:scripts`：31/31
- `cargo test -p easy-writing-core -p easy-writing-frontend -p shared-types`：49 个测试 binary 全部通过（exit=0）
- `cargo clippy --workspace --all-targets -- -D warnings`：通过
- `cargo check --target wasm32-unknown-unknown -p easy-writing-frontend`：通过
- `node scripts/check-version.mjs` / `node scripts/check-docs-schema.mjs`：通过
- 故意违规验证：4 类注入全部被对应护栏拦下，删除后重跑 exit=0

> 说明：默认 `target/` 在外置卷上链接会长时间卡在 U 状态；上述 Rust 验证使用
> `CARGO_TARGET_DIR=/tmp/ew-target` 完成，源码与命令不变。
