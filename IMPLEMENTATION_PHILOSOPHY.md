# Easy-writing 实现哲学（IMPLEMENTATION_PHILOSOPHY）

本文档沉淀 Easy-writing 在数据可靠性、错误处理、安全边界、性能权衡、测试验证与演进兼容性方面的核心工程原则。每条原则均对应仓库中已落地的实现与历史故障教训。

---

## 1. 单一权威来源，消除静默漂移

任何在多个子系统之间共享的规则、口径或常量，只允许存在一份实现。复制多份实现会造成编译通过、运行时结果不一致的隐性缺陷。

- **字数口径**：历史上编辑器、导入预览、导出降级各自实现了一套字符统计，导致导入与打开后字数不一致。现收敛至 `src-tauri/src/text_metrics.rs`，并由源码扫描测试拦截 `is_whitespace()).count()` 的重复实现。
- **共享类型**：前后端共用的 DTO 统一放在 `shared-types/`，避免字段增删时出现静默丢字段。
- **设置键名**：`app_setting` 键名统一收口至 `shared-types/src/settings_keys.rs`，消除裸字符串拼错后静默回落默认值的问题。
- **错误码**：密钥缺失统一由 `src-tauri/src/keys.rs` 构造 `KEY_MISSING:` 前缀，替代过去分散在三处、文案各异的自由文本。

---

## 2. 零丢稿与原子性优先

小说创作软件的首要可靠性目标是：在崩溃、断电、取消、写盘失败或 AI 调用异常时，不丢稿、不损坏本地数据库、不留下半成品。

- **嵌套安全的事务原子性**：多语句数据库写入（排序、级联删除、回收站恢复、设定保存与留档）统一使用 `db::setting_tx::with_savepoint`。`SAVEPOINT` 允许函数在外层已开启事务或独立连接两种上下文下均保持原子性。
- **主业务与附属副作用分离**：设定保存时，核心表更新与 `setting_change` 留档在同一 `SAVEPOINT` 内完成；词库索引更新（`db::lexicon::reindex_setting_terms`）作为附属副作用在提交后执行，失败仅记录日志，避免附属能力故障导致作者编辑回滚。
- **导出临时文件与原子重命名**：导出先写 `<目标名>.ew-export-part`，成功完成才 `rename` 覆盖目标路径；失败或协作式取消时一律清理临时文件。
- **窗口关闭异步同步保护**：`src-tauri/src/lib.rs` 在 `CloseRequested` 触发且已配置 WebDAV 时，通过 `AtomicBool` 防止重复启动关闭同步，并用 `tokio::time::timeout`（10 秒）限制最长等待时间，避免退出流程永久挂起。
- **编辑器并发编辑保护**：前端保存状态使用 `edit_seq` 单调序号判定保存期间是否产生新输入，避免异步保存返回后错误清除 dirty 标记。

---

## 3. 显式失败、可定位与诚实状态

静默吞错误和模糊提示会掩盖真实故障并误导排查方向。

- **禁止无差别吞错误**：数据库迁移历史上曾采用“无条件重跑 SQL 并 `let _ =` 忽略全部错误”的方式，无法区分“列已存在”与“磁盘只读 / 数据库被锁”。现 `run_legacy_safe_migrations` 仅显式容忍 `duplicate column name`，其余错误打印具体 SQL 语句并向上冒泡。
- **区分错误类别，指明排查方向**：密钥缺失统一返回 `KEY_MISSING:`，使前端能够将“本机缺少钥匙串条目”与“网络错误 / 401 / 服务端故障”区分开，避免引导用户去检查网络或代理。
- **单点容错与局部降级**：诊断中心（`src-tauri/src/diagnostics.rs`）对每项检查单独捕获 `Result`，单项异常仅标为 `Error`，其余项目正常执行；密钥体检读取配置失败时返回空列表而不阻断应用启动。
- **诚实跳过，不伪造结果**：对于当前架构暂未支持的诊断项（如未完成 AI 任务、可用磁盘空间等），直接返回 `DiagnosticStatus::Skipped` 并说明原因，不伪造占位时间或虚拟状态。

---

## 4. 安全边界与不可信输入假设

将所有外部边界（远端备份清单、导入文件、导出目标路径、WebView 参数）视为不可信输入，默认按最小权限处理。

- **凭据与内容隔离**：API Key 和 WebDAV 密码仅保存于系统钥匙串。不将凭据、章节正文、`key_ref` 写入日志、备份清单、诊断报告或测试数据。
- **白名单与路径校验**：备份清单校验（`sync/manifest.rs`）强制对表名执行 `COUNTED_TABLES` 白名单检查，禁止拼接外部字符串进 SQL；对资产相对路径校验 `images/` 前缀并拦截路径穿越；导出路径须经系统对话框授权并单次消费。
- **测试环境硬隔离**：所有测试一律在系统临时目录中执行，禁止触碰用户真实数据库与真实 WebDAV 目录。

---

## 5. 务实的性能与体积控制

优化决策基于桌面端（Tauri + WASM + SQLite）的实际瓶颈与量测结果，避免过早抽象。

- **发布构建分级调优**：顶层 `Cargo.toml` 为 `[profile.release]` 开启 `opt-level = 3`、`lto = true`、`codegen-units = 1`、`strip = true`；针对运行在浏览器 WebView 内的 `easy-writing-frontend` 单独设置 `opt-level = "s"`，优先缩减 WASM 体积。
- **SQLite 运行时调优**：`db::PragmaCustomizer` 为连接池设置 `busy_timeout = 5000`、`foreign_keys = ON`、`synchronous = NORMAL`、`temp_store = MEMORY`、`journal_size_limit = 67108864`（64MB 截断防止大导入后 WAL 长期膨胀）。数据库级持久设置 `PRAGMA journal_mode = WAL` 在连接池初始化后仅执行一次，避免 8 个并发预建连接抢锁导致 `database is locked`。
- **长篇场景按需加载**：章节列表仅加载元数据头（`list_chapter_headers`），编辑器仅加载当前单章正文；全书搜索采用 FTS5 trigram 索引并在不足 3 字符时回退 `LIKE`。
- **非阻塞后台执行**：导出等重 I/O 任务在 `spawn_blocking` 中运行，通过事件向前端上报进度与协作式取消。

---

## 6. 左移验证（Shift Left）与自动化护栏

尽量通过类型系统、静态检查和源码级契约测试在提交阶段拦截问题，而非依赖人工记忆或代码审查约定。

- **目录自动发现**：如 `ipc_argcase.rs` 递归扫描 `src/commands/`，避免硬编码文件列表导致新增模块逃逸检查。
- **源码级架构护栏**：`architecture_guards.rs`、`settings_keys_guard.rs`、`migration_inventory.rs`、`ipc_command_inventory.rs` 等测试直接守护“只能有一份实现”“每个表/命令/设置键都已登记”的不变量。
- **集成测试禁用 Mock 业务数据**：后端采用真实临时 SQLite（与可选真实 WebDAV 服务集成测试）验证完整 SQL、外键、事务与迁移阶梯；Node 侧 `tests/` 验证版本脚本、文档 schema 与 JS 桥接契约。
- **CI 六维门禁**：`version`、`schema-docs`、`frontend`、`backend`、`webdav`、`performance` 分层把关。

---

## 7. 向后兼容与克制演进

- **兼容历史数据**：新版本引入 `schema_version` 迁移阶梯、V3 备份清单（`COUNTED_SINCE_V3` 对老清单仅记提示而不阻断恢复），并保留无清单历史备份的降级结构校验路径。
- **按比例改动**：变更范围与任务目标匹配，不做无关重构；优先复用现有 crate、脚本与辅助函数。仅在注释中阐明关键设计动因（Why）与真实故障背景，保持代码本身自解释。

---

## 8. 常见反模式与推荐做法对照

| 反模式 | 推荐做法 |
| --- | --- |
| 在业务代码中另写字符数统计 | 调用 `crate::text_metrics::{tiptap_char_count, plain_char_count}` |
| 在前端和后端各自维护同名 struct | 统一定义在 `shared-types/src/` |
| 前端手写一次性 `*Args` 序列化结构体 | 使用 `frontend/src/tauri_api::invoke_cmd` 构建器 |
| 在 `db/` 之外直接写设定表或漏写 `setting_change` | 调用 `db::setting_tx::save_*_with_reason` |
| 用 `let _ = conn.execute(...)` 吞掉迁移或写入错误 | 仅匹配预期错误（如 `is_duplicate_column`），其余错误带上下文返回 |
| 把 `PRAGMA journal_mode = WAL` 放进连接池 `on_acquire` | 在初始化阶段单连接执行一次 |
| 在诊断或体检中对不支持项返回伪造的 `Ok` 或假时间戳 | 返回 `DiagnosticStatus::Skipped` 并写明原因 |
| 往仓库内写入测试库、样本正文或历史发布包 | 测试写入系统 tmpdir；构建产物与历史发布包不入库 |
