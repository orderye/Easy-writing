# 架构决策记录（ADR）

> 只记录本轮治理中「为什么这样做」以及被拒绝的方案。
> 格式：编号 · 决策 · 代价 · 影响 · 状态。

---

## ADR-001 词库联动下沉到 `setting_tx`，命令层不再写副作用

**背景**：手动保存角色/世界观会调用 `upsert_lexicon_term`，但 AI 提炼、
同人合并走 `setting_tx::save_*_with_reason`，不经过命令层钩子；删除设定
也不清理词条。三条写入路径对「设定是否进入词库」给出不同答案。

**决策**：
- `setting_tx::save_character/worldview/plot_with_reason` 成功提交后同步词库；
- `db::settings::delete_*` 软删除时按 `source_id` 清理对应词条；
- 命令层删除手写钩子；
- 入池资格收敛到 `db::lexicon` 的单一谓词。

**代价**：`setting_tx` 承担一个附属副作用（词库）。词库更新失败**不得**回滚
设定写入 —— 它必须是 best-effort，且失败要留日志。因此放在 savepoint 之外、
写入成功之后执行。

**影响**：AI 路径开始自动补全其创建的设定；删除角色后不再提示已删角色。
`save_plot` 首次与角色/世界观对齐。均为可见的小变化，记入进度表。

**状态**：已采纳（B2）。

---

## ADR-002 字数口径以 Tiptap `CharacterCount.characters()` 为唯一标准

**背景**：应用内显示、导出、导入、批量替换各算各的字数。Tiptap 的
`characters()` = 所有文本节点字符数 + 叶节点数（不插入块分隔符）。
导入侧用「非空白字符数」，会丢掉段内空格；导出降级路径也沿用该口径。

**决策**：
- 新增 `text_metrics` 模块，暴露 `tiptap_char_count(&Value)` 与
  `plain_char_count(&str)`（后者按「文本字符，不含块分隔符」定义）；
- 导入把段落文本按 Tiptap 口径计数；
- 导出降级路径复用同一函数；
- 加源码扫描测试：除 `text_metrics` 与 JS 桥自身外，不得再出现
  `chars().filter(|c| !c.is_whitespace()).count()` 作为字数定义。

**代价**：历史导入章节的 `word_count` 会与旧值不同（首次保存时纠正）。
不迁移历史数据：`word_count` 是派生值，下次保存会自愈。

**影响**：导入预览字数与打开后状态栏一致；导出降级章节字数与应用一致。

**状态**：已采纳（B1）。

---

## ADR-003 备份清单表集合由单一白名单派生，并加迁移一致性测试

**决策**：保留 `COUNTED_TABLES` 作为安全白名单（绝不把清单里的表名拼进 SQL），
但新增测试：迁移里的每张实体表必须出现在「计入备份」或「明确排除」两张清单之一；
新增表若两者都没有，测试失败并提示二选一。

**拒绝方案**：运行时从 `sqlite_master` 自动取全部表。
理由：会破坏 `verify_manifest` 的表名白名单（远端清单是不可信输入），
且会把 `schema_version`、FTS 影子表等非实体表卷进来。

**状态**：已采纳（B4）。

---

## ADR-004 IPC 命令扫描改为目录自动发现

**决策**：`ipc_argcase.rs` 不再维护 `COMMAND_SOURCES` 文件清单，改为递归扫描
`src-tauri/src/commands/**/*.rs`；删除硬编码命令数断言，改为「扫描到的命令数 > 0
且每个命令都必须带 snake_case」。

**代价**：测试会随命令模块增加自动扩展，失去「新增命令必须人工复核」的提醒。
用 `ipc_command_inventory` 的前后端比对补上这层提醒。

**状态**：已采纳（B4）。

---

## ADR-005 只在多语句写入处引入事务，不做全局 Repository 重构

**决策**：`reorder_volumes`、`reorder_chapters`、`delete_volume` 级联、
回收站恢复级联包 `with_savepoint`；不引入新的 DAO/Repository 抽象。

**理由（Deletion Test）**：删除事务包装，复杂性会扩散到每个调用方；
删除 Repository 层，SQL 反而更直接。只封装真正需要原子的多语句组合。

**状态**：已采纳（B5）。

---

## ADR-006 回收站恢复按「同一次删除的时间戳」判定

**背景**：旧实现恢复卷时恢复该卷下**全部**章节，恢复章节时无条件恢复其卷。
用户早先单独删掉的章节会被一次「恢复卷」顺手复活；恢复一个章节也会把
另有删除原因的卷带回来。

**决策**：级联删除只处理 `deleted_at IS NULL` 的子项；恢复只处理
`deleted_at` 与外层记录**相等**的子项（同一次 `datetime('now')` 写入）。

**代价**：SQLite `datetime('now')` 只有秒级精度。若用户在**同一秒**内
先单独删除子项、再删除父项，仍可能被一起恢复。这个概率远低于旧行为，
且不会造成数据丢失（只是多恢复一条）。

**状态**：已采纳（B5）。

---

## ADR-007 前端所有切章入口只保留 `request_switch_chapter`

**背景**：章节列表有未保存拦截与竞态保护，但大纲跳章、导入后切章各自
`get_chapter + set_content`，既不拦截未保存，也不更新 `current_volume`。

**决策**：所有入口构造/查找 `ChapterHeader` 后调用
`chapter_list::request_switch_chapter`；切章成功后由该函数同步当前卷。

**代价**：大纲页不再能直接拿到完整 `Chapter`，但它本来也不需要正文。

**状态**：已采纳（B6）。

---

## ADR-008 导入格式一次性切换，旧数据靠读取兼容而非迁移

**决策**：新导入直接写 Tiptap JSON；历史 HTML 章节不跑数据迁移，
由桥接在 `JSON.parse` 失败时按 HTML 交给 Tiptap，下次保存自然变为 JSON。

**理由**：数据迁移需要触碰用户库并处理失败回滚，风险高于收益；
`content` 是派生展示数据，读取兼容即可。导出仍对旧 HTML 标记 `degraded`，
直到它被保存一次。

**状态**：已采纳（B1）。

---

## ADR-009 暂不合并/重建的项

| 项 | 理由 |
|---|---|
| 前端 6 个模态的关闭/焦点逻辑 | 只有重复、没有语义走样；抽公共组件属于 UI 重构，风险大于收益 |
| 资产路径安全（JS/Rust/导出） | 跨语言无法共享实现；已有 `asset_protocol_scope` 等专项测试钉住边界 |
| 命令层 `pool.get().map_err()` 样板 | 约 100 处，纯样板；改它会把本轮 diff 放大到无法审查，收益仅是可读性 |
| AI 两个协议客户端 | 语义不同（OpenAI vs Anthropic），只共享 SSE 行缓冲；强行合并会制造条件分支 |
| 目录搬迁 | 不解决任何语义分叉 |

**状态**：记录，不做。
---

## ADR-010 设置键以 `shared-types` 常量为唯一来源

**背景**：同一批 `app_setting` 键在前后端各写字符串，拼错只会在运行时
静默回落到默认值。恢复白名单也只列了 3 个键，其余本机偏好会被远端覆盖。

**决策**：`shared-types/src/settings_keys.rs` 定义全部键与 `ALL_KEYS`；
前后端只引用常量；`LOCAL_ONLY_KEYS = ALL_KEYS`，恢复时保留全部本机设置。
`settings_keys_guard` 扫描源码：前端不得出现裸键，后端出现的键必须已登记。

**状态**：已采纳。

---

## ADR-011 保存状态用枚举，不用字符串

**决策**：`frontend/src/save_state.rs::SaveStatus` 取代
`"saved" / "dirty" / "saving" / "error"`。所有比较走 `is_saved()` /
`is_dirty()` 或枚举匹配。

**理由**：状态字符串拼错不会编译失败，切章保护会静默失效。

**状态**：已采纳。

---

## ADR-012 备份清单 v3 纳入用户模板/AI 对话/统计，并兼容 v2

**决策**：`MANIFEST_VERSION=3`，`COUNTED_TABLES` 增加
`prompt_template` / `chat_session` / `chat_message` /
`chapter_conflict_ignore` / `daily_stat`。
`COUNTED_SINCE_V3` 中的表在 v1/v2 清单缺键时只记 note，不阻断恢复；
v3 清单缺键仍是 fatal。

**拒绝方案**：直接把新表加进 v2 白名单 —— 会让历史备份因缺键无法恢复。

**状态**：已采纳。

---

## ADR-013 大纲直接读中央 `volumes_list` / `chapters_map`

**背景**：大纲为每卷/每章各建一个 `RwSignal` 快照，`keyed For` 不重建子项，
Structure 修改后旧快照会把新值覆盖回去。

**决策**：大纲的输入直接读写中央信号；修改当前章摘要时同时写
`current_chapter`，触发 Structure 的同步 Effect。`PolishButton` 改为
`content: Signal` + `on_adopt` 回调，调用方负责写回自己的状态。

**状态**：已采纳。

---

## ADR-014 所有弹层走 `ModalShell`，资产路径用共享 fixture 对齐

**决策**：
- 24 个弹层统一使用 `components/common/modal.rs::ModalShell`：遮罩、Esc、
  点击遮罩、`role=dialog`、点卡片不关闭。
- 资产路径规范化保留 JS（桥接）与 Rust inline_js 两份实现（跨语言无法共享
  代码），但共用 `tests/fixtures/asset_paths.json`；两边测试读同一份契约。
  Tiptap 桥的 `normalize_asset_url` 委托 `js/src/asset-path.js`，不再自己一套。

**状态**：已采纳。

---

## ADR-015 主题/设置保存/历史版本回退各自只保留一个入口

**主题**：`frontend/src/theme.rs` 提供 `apply_theme` / `set_theme` /
`cycle_theme`。所有用户操作只调 `set_theme` 或 `cycle_theme`，启动加载只调
`apply_theme`，不再各页面手写 `set_app_setting(THEME)`。护眼 `sepia`
同时出现在偏好页与快速切换循环里。

**设置保存**：偏好页与保留策略收集每一条 `write_setting` 的错误；
只要有一条失败，就显示「未保存」并且不应用 live 值，避免 UI 显示一个
没有落库的状态。

**历史版本回退**：回退命令写库后，不再手写 `set_content`，而是走
`do_switch_chapter`，由统一通道同步 `current_volume`、章节列表与 pending。

**状态**：已采纳。

---

## ADR-016 旧 HTML 字数、词库优先级、导入结果与 Tiptap 双 API

**旧 HTML 字数**：章节装载成功后以编辑器 `get_word_count()` 为准，
DB 里的旧口径只在编辑器未挂载时兜底。避免首次输入时状态栏跳变。

**词库分类**：同一词被多个来源使用时按固定优先级
`character > plot > worldview > custom > corpus` 决定展示分类；
低优先级来源不覆盖高优先级。删除高优先级来源后由 sync 回落到仍存在的来源。
不引入 provenance 表：当前规则已能表达“共享词条”的主要语义，且避免迁移成本。

**导入词库**：`import_lexicon_terms` 返回
`LexiconImportResult { imported, skipped }`，前端展示跳过条目与原因；
不再静默丢弃超长/空词条。

**Tiptap API**：`insert_at_cursor` 折叠选区到末尾后插入；
`replace_selection` 显式 `deleteSelection` 后插入。两者不再同名同义。

**状态**：已采纳。

