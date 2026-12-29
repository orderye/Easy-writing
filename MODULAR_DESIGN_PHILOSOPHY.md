# Easy-writing 模块化设计哲学（MODULAR_DESIGN_PHILOSOPHY）

本文档说明 Easy-writing 的分层架构、模块边界、依赖方向、解耦原则与标准扩展路径。

---

## 1. 顶层结构与工具链分离

仓库采用 Rust Workspace 与前端原生 JS 构建工具链并存的布局：

| 目录 | 定位 | 产物 / 工具链 |
| --- | --- | --- |
| `shared-types/` | 前后端中立契约层（共享 DTO、枚举、`settings_keys`） | Rust crate `shared-types` |
| `src-tauri/` | 桌面端核心与业务后端（Tauri 命令、DB、AI、Agent、导入导出、WebDAV 同步、诊断） | Rust crate `easy-writing-core` |
| `frontend/` | WebView UI 层（Leptos 0.7 CSR，全局信号状态、视图组件、IPC 与 JS 桥接封装） | Rust crate `easy-writing-frontend` → WASM（trunk） |
| `js/` | 原生 JS 生态桥接源（Tiptap 编辑器、力导向关系图、液态玻璃特效） | esbuild IIFE → `frontend/public/*.bundle.js` |
| `scripts/` | 工程运维与门禁 CLI（版本校验、文档 schema/链接校验、发布门禁、CI 重试） | Node.js ESM / Shell |
| `tests/` | 源码级前端契约与脚本门禁测试 | `node:test` |
| `src-tauri/tests/` | Rust 集成测试、迁移/安全/IPC/架构护栏测试 | `cargo test` |

`tests/` 与 `src-tauri/tests/` 分属 Node 与 Cargo 两条工具链，保持分离符合各自生态标准，避免强行合并破坏自动发现机制。

---

## 2. 分层依赖架构

```mermaid
flowchart TD
    subgraph UI["表现与交互层 (frontend + js)"]
        Components["components/*"]
        State["state::AppContext / save_state / theme"]
        Bridge["bridge/* → js/src/*.js"]
        TauriApi["tauri_api::invoke_cmd"]
    end

    subgraph Contract["中立契约层 (shared-types)"]
        SharedTypes["shared-types (DTO / Enum / settings_keys)"]
    end

    subgraph Cmd["IPC 适配层 (src-tauri/src/commands)"]
        Commands["commands/* (rename_all = snake_case)"]
    end

    subgraph Domain["领域服务层 (src-tauri/src)"]
        AI["ai/* (context / consistency / gateway)"]
        Agent["agent/* (extraction / polish / dispatcher)"]
        Sync["sync/* (backup / restore / manifest / retention / device / webdav)"]
        IO["import/* & export/*"]
        Other["asset / replace / diagnostics / keys / keyring / text_metrics"]
    end

    subgraph Data["持久化与解耦层 (src-tauri/src/db)"]
        SettingTx["setting_tx.rs (统一写入事务通道)"]
        SettingView["setting_view.rs (只读设定索引视图)"]
        Tables["novel / volume / chapter / settings / lexicon / trash / ..."]
    end

    Components --> State
    Components --> Bridge
    Components --> TauriApi
    State --> SharedTypes
    TauriApi -->|Tauri IPC snake_case| Commands
    Commands --> Domain
    Commands --> Data
    Commands --> SharedTypes
    AI --> SettingView
    Agent --> SettingTx
    IO --> Other
    Sync --> Tables
    SettingTx --> Tables
    SettingView --> Tables
    Domain --> SharedTypes
    Data --> SharedTypes
```

依赖规则：

1. `shared-types` 位于最底层，不依赖 `src-tauri` 或 `frontend`。
2. `frontend` 仅通过 `tauri_api::invoke_cmd` 与后端通信，不直接依赖 `src-tauri`。
3. `commands/` 只负责参数接收、状态获取、错误处理与调度编排，不承载复杂事务逻辑。
4. 领域模块（`ai`、`agent`、`sync`、`import`、`export`）通过 `db/` 访问持久化数据，不绕过 `setting_tx` 与 `setting_view`。

---

## 3. MIT 公理设计下三角解耦原则

依据 Easy-writing 在 `Docs/Easy-writing 功能需求FR与MIT公理设计分析.md` 中的设计分析，系统通过**消除上三角回写闭环**将架构收敛为下三角解耦设计（Decoupled Design）：

- **统一写入收口（`db::setting_tx.rs`）**：提炼采纳、同人合并、冲突裁决落库、伏笔回收、手动编辑与变更撤回曾直接分散写入多张设定表，形成跨模块双向耦合。现全部收口到 `setting_tx.rs`，由该单一通道保证核心表写入与 `setting_change` 留档在 `SAVEPOINT` 内原子完成。
- **只读索引视图（`db::setting_view.rs`）**：`ai/context.rs`（上下文预算装配）与 `ai/consistency.rs`（冲突检测）曾各自维护设定查询与组装逻辑。现统一单向消费 `setting_view.rs`，隔离读写职责。
- **附属副作用后置**：词库重建（`db::lexicon::reindex_setting_terms`）位于主事务提交之后，降低设定核心层对辅助索引层的耦合。

---

## 4. 后端模块边界（`src-tauri/src/`）

| 模块 | 单一职责 | 关键边界约束 |
| --- | --- | --- |
| `lib.rs` | Tauri 组合根（Composition Root） | 管理 `DbPool`、`ExportState`，挂载退出同步钩子与注册全部命令 |
| `commands/` | IPC 入口适配（按领域拆分为 `ai_cmd`、`config_cmd`、`diagnostics_cmd`、`export_cmd`、`search_cmd`、`sync_cmd`、`update_cmd`、`mod.rs`） | 全部标注 `rename_all = "snake_case"`；不直接拼接复杂 SQL |
| `db/` | SQLite 连接池、迁移阶梯与表级 DAO | 多语句写入走 `with_savepoint`；设定写入走 `setting_tx.rs`；只读汇总走 `setting_view.rs` |
| `ai/` | 模型网关（`gateway`、`openai`、`anthropic`）、上下文装配（`context`）、一致性冲突检测（`consistency`） | 协议差异封装在对应适配器内；只读消费 `setting_view` |
| `agent/` | 提炼编排（`extraction`）、润色（`polish`）、结果处理（`outcome`）、调度（`dispatcher`） | 候选结果先入候选池隔离，采纳时走 `setting_tx` |
| `sync/` | WebDAV 客户端、一致性备份、旁挂清单校验、保留策略、设备状态保护与原子恢复 | 远端清单视为不可信输入；不上传凭据 |
| `import/` | TXT / MD / EPUB 解析与入库 | 正文统一通过 `paragraphs_to_tiptap_json` 转 Tiptap JSON，字数统一走 `text_metrics` |
| `export/` | TXT / DOCX / EPUB 导出 | 通过 `ExportWriter` trait 统一“写章 + 收尾”接口；路径须经 `ExportState` 授权 |
| `asset.rs` | 图片资产存储、引用检查、孤儿清理 | 相对路径严格限定在 `images/` 下 |
| `replace.rs` | 节点级批量替换与整批撤销 | 与 `text_metrics`、`setting_tx` 保持一致 |
| `diagnostics.rs` | 作品诊断与恢复中心 | 严格只读、单项容错、诚实跳过、不泄漏敏感数据 |
| `keys.rs` / `keyring.rs` | 系统钥匙串抽象与 `KEY_MISSING` 体检 | 密钥不入库、不入日志、不入备份清单 |
| `text_metrics.rs` | 字数统计唯一实现 | 不依赖业务层与数据库层 |

---

## 5. 前端模块边界（`frontend/src/` 与 `js/src/`）

| 模块 | 单一职责 |
| --- | --- |
| `app.rs` / `workspace.rs` | 应用根布局与工作台装配 |
| `state/mod.rs` | 全局响应式状态 `AppContext`（`RwSignal`）与跨组件协调字段（如 `edit_seq`、`pending_editor_content`、`pending_sync_notice`） |
| `tauri_api/mod.rs` | 唯一 IPC 调用封装 `invoke_cmd` |
| `bridge/` | Rust ↔ JS 安全桥接层（`tiptap`、`graph`、`asset`、`theme`、`events`） |
| `save_state.rs` | 自动保存与手动保存状态机，结合 `edit_seq` 防止异步覆盖 |
| `theme.rs` | 主题、背景样式、透明度和玻璃模式状态同步 |
| `keymsg.rs` | `KEY_MISSING` 等机器可判定错误码向用户提示文案的映射 |
| `components/` | 按功能域划分的 UI 组件（`layout`、`editor`、`novel`、`structure_panel`、`settings_panel`、`ai`、`search`、`export`、`config`、`common`、`icons.rs`） |
| `js/src/` | Tiptap、力导向关系图、液态玻璃特效原生 JS 实现，打包后供 WebView 加载 |

---

## 6. 标准扩展路径

新增能力时，保持“新增独立单元、最小改动既有核心”的方式：

| 扩展场景 | 标准步骤 |
| --- | --- |
| 新增 Tauri 命令 | 在 `commands/<domain>_cmd.rs` 定义（标注 `rename_all = "snake_case"`）→ 注册进 `lib.rs::generate_handler!` → 前端通过 `invoke_cmd` 调用 |
| 新增共享数据结构 | 定义于 `shared-types/src/lib.rs` → 前后端共同引用 |
| 新增 `app_setting` 键 | 在 `shared-types/src/settings_keys.rs` 新增常量并加入 `ALL_KEYS` |
| 新增数据库表 | 新增 `src-tauri/migrations/V0XX__*.sql` → 更新 `db/mod.rs` 的 `BASELINE_VERSION` 与 `migrations` 数组 → 在 `sync/manifest.rs` 的 `COUNTED_TABLES` 或 `EXCLUDED_FROM_COUNTS` 中登记 |
| 新增导出格式 | 实现 `export::ExportWriter` trait（`write_chapter` + `finish`），复用分卷调度、临时文件原子重命名与进度取消机制 |
| 新增诊断检查项 | 在 `diagnostics.rs::ids` 注册稳定机器键，编写独立只读检查函数并通过 `from_result` 聚合 |
| 新增 LLM 协议适配器 | 在 `src-tauri/src/ai/` 新增适配器文件并接入 `gateway.rs`，保持上层 `agent/` 与前端无感 |

---

## 7. 模块拆分与内聚判据

- **按业务边界和变化频率拆分**：如 `commands/`、`db/`、`sync/`、`export/`、`components/` 各自按子域独立成文件，减少多人/多任务并发修改冲突。
- **跨边界只暴露最小接口**：如 `export::ExportWriter` 仅暴露 `write_chapter` 和 `finish`；`db::setting_tx::with_savepoint` 仅暴露原子执行闭包。
- **不为了抽象而抽象**：小体量工具函数留在所属模块内，仅当跨模块真实复用或存在“唯一口径”约束时才上提为独立模块（如 `text_metrics.rs`、`keys.rs`）。
