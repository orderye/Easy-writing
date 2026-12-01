# 架构熵治理 · 任务池

> 分支：`chore/architecture-entropy`（从 `main` @ `8f5ab80` 切出）
> 规则：按「热点程度 × 份数 × 已走样程度 ÷ 风险」排序；每批只做一组内聚改动，
> 先补测试锁行为，再改实现。对外契约与数据表结构不在本任务内变更。

## 评分口径

- **热点**：近 90 天该概念相关文件的提交次数（`git log --name-only`）。
- **份数**：同一语义的实现拷贝数。
- **走样**：各份在阈值、过滤条件、错误处理、默认值上的实际差异。
- **风险**：改错后影响用户数据的程度；风险越高，越需要先有回归测试。

## 前 15 项

| # | 概念 | 份数 / 位置 | 已走样 | 风险 | 批次 | 状态 |
|---|---|---|---|---|---|---|
| 1 | 设定写入后的词库联动 | `commands/mod.rs` 手写钩子；`setting_tx.rs` AI 路径无钩子；`db/lexicon.rs` 同步另一套 | 手动保存会索引；AI 提炼/合并不会；删除设定不清理词条；`save_plot` 完全不索引 | 中高：自动补全缺词、删过的角色仍被提示 | B2 | 已完成 `f191039` |
| 2 | 词库入池资格 | `commands/mod.rs`（2–20 / 2–30 / 2–40）、`db/lexicon.rs`（2–20 / 2–25 / 2–30） | 四套长度阈值与分类规则；`upsert` 失败被 `let _ =` 吞掉并计入成功数 | 中：词库内容随入口不同而不同 | B2 | 已完成 `f191039` |
| 3 | 字数口径 | `import/common.rs::count_words`、`export/doc.rs`、`js/src/tiptap-bridge.js`、`replace.rs`、`daily_stat` | import 用「非空白字符数」，编辑器用 Tiptap `characters()`（含内部空格、叶节点）；导出降级路径又用非空白字符 | 高：导入后首次保存字数会跳变；导出字数与应用显示不一致 | B1 | 已完成 `61b6026` |
| 4 | 软删除级联 / 恢复 | `db/trash.rs`、`db/volume.rs`、`db/chapter.rs`、`db/novel.rs`、`asset.rs` | 删除卷连带删章；恢复卷会恢复该卷**全部**章（含此前单独删除的）；恢复章会无条件复活其卷 | 中高：回收站语义不精确，可能复活用户不想要的内容 | B5 | 已完成 `08d01b8` |
| 5 | 多语句写入原子性 | `db/volume.rs::reorder_volumes`、`db/chapter.rs::reorder_chapters`、`delete_volume`、`trash::restore_*` | 循环逐条 UPDATE、无事务；中途失败留下半套顺序/级联 | 中高：排序与级联可半完成 | B5 | 已完成 `08d01b8` |
| 6 | 备份完整性表清单 | `sync/manifest.rs::COUNTED_TABLES`、`migrations/*.sql`、`Docs/实施计划 §五` | 三处各自维护；新增表不更新 COUNTED_TABLES 不会被任何检查发现 | 中：备份校验静默漏表 | B4 | 已完成 `196e93f` |
| 7 | 应用设置键与默认值 | `frontend/src/app.rs`、`app_shell.rs`、`pref_tab.rs`、`config/app_settings.rs`、后端各模块常量 | 同一键在前后端各写字符串；默认值 16 / 1.8 / 30 在多处重复；拼错只会在运行时静默回落 | 中：设置失效难定位 | B8 | 已完成：`settings_keys` 常量 + 跨语言扫描 |
| 8 | IPC 契约护栏 | `tests/ipc_argcase.rs`（硬编码 122 + 8 个 COMMAND_SOURCES）、`tests/command_key_sweep.rs`（手写列表） | 新增命令模块不在文件清单内就完全不校验；命令数常量每次改都要改测试 | 中：契约护栏可能漏覆盖 | B4 | 已完成 `196e93f`（命令注册双向检查） |
| 9 | `normalize_title` | `import/common.rs`（压缩空白、保留大小写）、`agent/extraction.rs`（去空格 + 小写） | 同名函数两种语义，未来极易误用 | 中：去重/导入匹配可能用错口径 | B2 | 已完成 `f191039`（改名 normalize_title_key） |
| 10 | 别名 JSON 解析 | `setting_view.rs::parse_aliases`、`agent/extraction.rs`、`db/lexicon.rs`、`commands/mod.rs` | 三处直接 `serde_json::from_str::<Vec<String>>`，容错一致但入口分散 | 低中：格式变化要改多处 | B2 | 已完成 `f191039` |
| 11 | 词库扫描的类别/计数 | `db/lexicon.rs::scan_and_extract_corpus_terms` | 已分类词条会被 `upsert(category="corpus")` 降级；插入失败仍计入 `extracted` | 中：人工/角色词条权重被覆盖、计数虚高 | B2 | 已完成 `f191039` |
| 12 | 保存状态字符串 | `save_state.rs`、`save_button.rs`、`app_shell.rs`、`status_bar.rs` | `"saved"/"dirty"/"saving"/"error"` 散落；拼错不会编译失败 | 中：状态机误判可阻断切章 | B9 | 已完成：`SaveStatus` 枚举 |
| 13 | 前端模态关闭行为 | 6 个 modal 各自处理遮罩/Escape/焦点 | 行为不一致，新增弹窗要重复实现 | 低中：UX 不一致 | B12 | 已完成：24 个弹层统一 `ModalShell` |
| 14 | 资产路径安全 | `frontend/src/bridge/asset.rs`、`export/assets.rs`、`asset.rs` | JS/Rust/导出各自白名单，语义相近但无法共享代码；已有专项测试 | 中：越界读取 | B12 | 已完成：共享 fixture 跨语言对齐 |
| 15 | 命令层样板 | `commands/*.rs` 约 100 处 `pool.get().map_err(...)` | 仅是样板，不是语义分叉；错误串丢失上下文 | 低：收益小于改动面 | 记录不做 | 暂缓 |

> 额外发现并已修复的前端数据安全问题（不在原评分表内）：
> 工作区加载失败被当成空作品自动建卷建章、保存时编辑器未挂载会覆盖整章、
> 大纲/导入切章绕过未保存拦截、切章不同步当前卷。见 `2bef914`。

> 第 13–15 项按「只有两份/未走样/收益低于风险」原则**记录但不做**，
> 避免为了目录整齐而制造无价值改动。

## 已发现的 bug（逐条登记，修复时回填）

| ID | 影响 | 复现 | 修复 | 状态 |
|---|---|---|---|---|
| BUG-1 | AI 提炼/合并出的角色与设定不会进入词库；手动保存的会 | 接受一条 AI 角色候选 → `list_lexicon` 无该角色；再点「同步词库」才出现 | 把词库联动下沉到唯一写入口 `setting_tx` | 已修 `f191039` |
| BUG-2 | 删除角色/世界观/剧情后，词库仍保留其词条，自动补全继续提示 | 建角色「张三」→ 删除 → `list_lexicon` 仍有「张三」 | 删除时按 `source_id` 清理词条并重新同步共享别名 | 已修 `f191039` |
| BUG-3 | 导入字数与应用内字数口径不同，首次保存后总字数跳变 | 导入含英文空格的段落（如 `hello world`）→ 打开章节保存 → 作品总字数增加 1 | 统一字数函数并让导入使用 Tiptap 口径 | 已修 `61b6026` |
| BUG-4 | 词库扫描会把已分类词条降级为 `corpus`，并虚报新增数 | 先建角色「沈砚」→ 正文出现 4 次 → 同步词库 → 词条 category 变成 corpus | 扫描只新增缺失词条，不覆盖已有分类 | 已修 `f191039` |
| BUG-5 | 备份清单不统计新增表时，完整性校验不会报错 | 新增一张实体表 → 仍可生成/校验清单 | 清单表集合与迁移表集合加机器护栏 | 已修 `196e93f` |
| BUG-6 | 卷/章排序中途失败会留下部分新顺序 | 排序写入过程中 SQLite 报错（锁/磁盘满） | reorder / 级联 / 恢复包 savepoint | 已修 `08d01b8` |

## 停止条件

- 前 15 项做完；或
- 连续 3 批既未发现 bug、也未消除走样重复；或
- 7 批预算用完。
