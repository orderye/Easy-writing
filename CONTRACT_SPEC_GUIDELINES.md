# Easy-writing 契约规范指南（CONTRACT_SPEC_GUIDELINES）

本文档定义 Easy-writing 跨模块、跨进程、跨工具链及持久化边界的显式契约、唯一权威来源（SSOT）与自动化护栏规则。所有功能新增、重构与缺陷修复必须遵守本文契约。

---

## 1. 契约边界总览

| 契约域 | 唯一权威来源 | 机器护栏 / 验证入口 |
| --- | --- | --- |
| 前后端共享数据结构 | `shared-types/src/lib.rs` | `src-tauri/tests/architecture_guards.rs` |
| `app_setting` 键名 | `shared-types/src/settings_keys.rs` | `src-tauri/tests/settings_keys_guard.rs` |
| Tauri IPC 命令注册与参数名 | `src-tauri/src/commands/` + `src-tauri/src/lib.rs` | `src-tauri/tests/ipc_argcase.rs`、`ipc_arg_encoding.rs`、`ipc_command_inventory.rs`、`command_key_sweep.rs` |
| 章节正文与字数口径 | Tiptap JSON + `src-tauri/src/text_metrics.rs` | `src-tauri/tests/architecture_guards.rs`、`import_content_format.rs` |
| 设定变更与多语句原子性 | `src-tauri/src/db/setting_tx.rs` | `src-tauri/tests/setting_decoupling.rs`、`transaction_atomicity.rs` |
| 数据库迁移阶梯 | `src-tauri/migrations/` + `src-tauri/src/db/mod.rs` | `src-tauri/tests/migration_ladder.rs`、`migration_inventory.rs` |
| 备份清单与表名白名单 | `src-tauri/src/sync/manifest.rs` | `src-tauri/tests/backup_integrity.rs`、`restore_safety.rs` |
| 密钥缺失错误码 | `src-tauri/src/keys.rs` | `src-tauri/tests/key_missing.rs` |
| 导出路径授权与取消状态 | `src-tauri/src/export/mod.rs` | `src-tauri/tests/export_novel.rs` |
| 版本号与发布 tag | `package.json` / 各 `Cargo.toml` / `tauri.conf.json` / `Cargo.lock` | `scripts/check-version.mjs`、`tests/scripts/check_version.test.js` |
| 文档链接与 schema 一致性 | `Docs/` + `scripts/` | `scripts/check-docs-links.mjs`、`scripts/check-docs-schema.mjs` |

---

## 2. IPC 契约

### 2.1 后端命令声明与注册

- `src-tauri/src/commands/` 下的每个 Tauri 命令必须标注 `#[tauri::command(rename_all = "snake_case")]`。
- 每个命令必须注册进 `src-tauri/src/lib.rs` 的 `tauri::generate_handler![...]` 宏中。
- `ipc_argcase.rs` 通过递归扫描 `src/commands/` 目录自动发现全部源文件，新增命令模块无需手工登记测试清单。
- 前端与后端的参数键名统一为 `snake_case`，禁止混用 `camelCase`。

### 2.2 前端调用封装

- 前端通过 `frontend/src/tauri_api/mod.rs` 的 `invoke_cmd("command_name")` 构建器发起调用，禁止在业务组件中散落手写一次性的 `*Args` 参数结构体。
- 命令名使用 `&'static str`，禁止在运行期拼接命令名。
- 必填参数使用 `.arg("snake_case_key", value)`，可选参数（对应后端 `Option<T>`）使用 `.opt("snake_case_key", opt_value)`，无返回值命令使用 `.send_unit()`。

### 2.3 共享类型契约

- 所有通过 IPC 返回给前端的结构体与枚举统一定义在 `shared-types/src/`。
- 禁止在 `frontend/src/` 与 `src-tauri/src/` 中分别定义同名结构体，避免字段漂移导致反序列化静默丢失字段。

---

## 3. 数据与持久化契约

### 3.1 正文格式契约

- `chapter.content` 字段只允许存储合法的 Tiptap JSON（顶层 `type` 为 `"doc"`）。
- 文档导入（TXT / MD / EPUB）必须经过 `paragraphs_to_tiptap_json` 转换，禁止写入 HTML 字符串。

### 3.2 字数统计契约

- 应用内字数统计（状态栏、导入预览、导出摘要、批量替换、每日净增统计）只能调用 `src-tauri/src/text_metrics.rs`：
  - `tiptap_char_count` / `tiptap_json_char_count`：用于 Tiptap JSON 正文，口径与编辑器 `CharacterCount.characters()` 一致（文本字符数 + `image` / `hardBreak` / `horizontalRule` 叶节点各计 1；空段落无 `content` 仍按容器计 0）。
  - `plain_char_count`：用于纯文本导入预览与无法解析 JSON 的历史章节，仅剔除 `\n` / `\r`，保留段内空格。
- 禁止在业务模块中另行编写 `chars().filter(|c| !c.is_whitespace()).count()`。

### 3.3 设置键名契约

- `app_setting` 表的所有键名必须定义为 `shared-types/src/settings_keys.rs` 中的常量并加入 `ALL_KEYS`。
- 前端禁止出现裸字符串设置键名。
- 后端读写的设置键必须属于 `ALL_KEYS`。
- 设备级偏好键同步维护在 `LOCAL_ONLY_KEYS` 中，远端备份覆盖恢复时保留本机值。

### 3.4 设定写入与事务原子性契约

- 所有对核心设定表（`worldview_entry`、`character`、`plot_item`、`chapter.summary`、`novel.synopsis`）的写入、提炼采纳、同人合并、冲突裁决落库、伏笔回收与变更撤回，必须走 `src-tauri/src/db/setting_tx.rs` 的 `save_*_with_reason` 或对应收口函数。
- 设定保存与 `setting_change` 留档必须在同一 SQLite `SAVEPOINT` 内完成；词库联动（`db::lexicon::reindex_setting_terms`）作为附属副作用放在 `SAVEPOINT` 提交之后执行，其失败仅记录日志，不触发设定回滚。
- 所有多语句写入（排序、级联删除、回收站恢复、批量更新）必须包裹 `setting_tx::with_savepoint`，确保外层无论是否已开启事务均可安全嵌套并保证原子性。

### 3.5 数据库迁移与备份清单契约

- 数据库迁移脚本位于 `src-tauri/migrations/V00X__*.sql`，当前基线版本为 `db::BASELINE_VERSION`（当前为 `11`）。
- 每次新增数据库表，必须同时更新以下 4 处：
  1. `src-tauri/migrations/` 新增迁移脚本；
  2. `src-tauri/src/db/mod.rs` 中的 `BASELINE_VERSION`；
  3. `src-tauri/src/db/mod.rs` 的 `migrations` 数组（迁移阶梯）；
  4. `src-tauri/src/sync/manifest.rs` 的 `COUNTED_TABLES`（需纳入完整性校验的用户内容表）或 `EXCLUDED_FROM_COUNTS`（须附明确排除理由的凭据、派生索引或本地偏好表）。
- `manifest.rs` 为旁挂文件（`backup_xxx.db.gz.json`），当前格式版本 `MANIFEST_VERSION = 3`，兼容下限 `MIN_SUPPORTED_MANIFEST_VERSION = 1`。仅当字段语义出现不兼容变化时递增 `MANIFEST_VERSION`。

---

## 4. 错误与状态契约

### 4.1 密钥缺失错误码

- 涉及系统钥匙串缺失凭据（模型接口 `llm_profile.key_ref` 或 `webdav_config.pwd_ref`）的错误，必须统一通过 `src-tauri/src/keys.rs::key_missing(scope, detail)` 构造。
- 错误字符串以 `KEY_MISSING: ` 前缀开头（格式：`KEY_MISSING: <scope> · <detail>`），前缀供程序判定（`is_key_missing`），后半句用于向用户展示原因与引导路径。

### 4.2 诊断报告契约

- `src-tauri/src/diagnostics.rs` 为只读聚合层，禁止修改数据库或删除文件。
- 每项诊断必须独立捕获错误并返回 `DiagnosticStatus::Error`（错误摘要截断至 240 字符），禁止因单项失败中断整体报告。
- 当前架构不支持的检查项必须返回 `DiagnosticStatus::Skipped` 并说明原因，禁止伪造时间戳或进度。
- 诊断报告仅包含状态、计数与固定文案摘要，禁止包含密钥内容、`key_ref` 或章节正文。

### 4.3 编辑器保存状态契约

- `frontend/src/state/mod.rs` 中的 `edit_seq` 在每次编辑器内容变更时自增。保存开始时记录当前 `edit_seq`，异步落盘返回时仅当序号未变化才允许清除 dirty 状态，避免覆盖保存期间新输入的正文。
- `pending_editor_content` 采用“最后写入胜出”语义：编辑器尚未挂载时连续切换章节，后一次写入覆盖前一次。

---

## 5. 安全与不可信输入契约

- **凭据零泄漏**：API Key、WebDAV 密码仅存储于系统钥匙串（`src-tauri/src/keyring.rs`）。数据库、备份清单、诊断报告、日志、测试样本与文档均禁止写入明文凭据或章节正文。
- **备份清单零信任**：`manifest.rs::verify_manifest` 将远端清单视为不可信输入。`entity_counts` 键名必须命中 `COUNTED_TABLES` 白名单，禁止将清单字符串直接拼入 SQL；资产相对路径必须校验落在 `images/` 前缀下并拦截路径穿越；明确区分“清单不存在（兼容历史备份）”与“清单损坏 / 版本不支持 / 校验不匹配（拒绝覆盖）”。
- **导出路径授权**：`export_novel` 必须通过 `ExportState::take_approved_path` 消费由系统“另存为”对话框（`choose_export_file`）登记的已授权路径，且单次有效，防止绕过对话框任意写盘。
- **导出原子落盘**：导出先写入 `<目标名>.ew-export-part` 临时文件，全部完成后再 `rename` 至目标路径；失败或取消时清理临时文件。
- **测试数据隔离**：所有自动化测试必须使用系统临时目录（Rust 使用 `ew_it_*`，Node 使用 `ew-checkver-*` / `ew-docschema-*`），禁止接触用户真实数据库与真实 WebDAV 目录。

---

## 6. 版本号与发布契约

- 对外版本与 Git 发布 tag 统一为 `yy.xxxx.q`（两位公历年、四位月日、当日构建序号字母 `a`–`z`，例如 `26.1228.a`）。
- 因 Cargo / npm / Tauri 遵循 SemVer 2.0.0（第三段须为数字），以下文件统一映射为 `yy.xxxx.0-q`（例如 `26.1228.0-a`）：
  - `package.json`
  - `src-tauri/Cargo.toml`
  - `frontend/Cargo.toml`
  - `shared-types/Cargo.toml`
  - `src-tauri/tauri.conf.json`
  - `Cargo.lock`
- 发版前必须通过 `node scripts/check-version.mjs --tag v<yy.xxxx.q>` 校验。

---

## 7. 前端 JS 桥接契约

- 原生 JS 桥接源码位于 `js/src/`（`tiptap-bridge.js`、`graph-bridge.js`、`liquid-glass.js`），通过 `pnpm build:bridge`（esbuild IIFE 打包）输出至 `frontend/public/*.bundle.js`。
- Rust 侧通过 `frontend/src/bridge/` 访问桥接能力，前端业务组件不直接操作裸 `window` 全局对象。
- 桥接契约与语义由 `tests/frontend/tiptap_api_semantics.test.js`、`gallery_and_bridge.test.js`、`bundle_graph.test.js`、`asset_path_parity.test.js`、`asset_traversal.test.js` 守护。

---

## 8. 契约变更检查清单

提交涉及契约边界的改动前，逐项核对：

1. 新增/修改 IPC 命令：是否标注 `rename_all = "snake_case"`、是否注册进 `generate_handler!`、前端是否使用 `invoke_cmd` 且键名一致。
2. 新增/修改返回值类型：是否仅定义于 `shared-types/`。
3. 新增/修改 `app_setting` 键：是否加入 `shared-types/src/settings_keys.rs::ALL_KEYS`。
4. 新增/修改数据库表：是否同步更新迁移脚本、`BASELINE_VERSION`、`db/mod.rs` 迁移数组、`manifest.rs` 计数表/排除表。
5. 新增/修改设定写入逻辑：是否经过 `db::setting_tx` 与 `with_savepoint`。
6. 新增/修改字数计算：是否复用 `text_metrics.rs`。
7. 是否运行受影响范围的校验命令：`pnpm test`（覆盖 `test:frontend`、`test:scripts`、`test:backend`）或对应定向测试。
