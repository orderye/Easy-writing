# Easy-writing · 文档体系索引与全景导航

<!-- kimi-badge -->
[![powered by KimiCode](../.github/assets/kimi-badge.svg)](https://www.kimi.com/code)

欢迎查阅 Easy-writing（中长篇小说工作台）项目文档库。本文档为 `Docs/` 目录的总索引，厘清各项设计方案、演进报告、重构记录与工程规范的生命周期与相互关系。

---

## 一、 文档体系全景图

```mermaid
flowchart TD
    Docs["Docs 核心文档库"]

    Docs --> Baselines["🏛️ 产品与架构基线 (Archived)"]
    Docs --> Milestones["🔬 专项重构与演进报告"]
    Docs --> Remediation["🛡️ 质量审校与整改方案"]
    Docs --> Operations["🛠️ 工程协作与发布规范"]

    Baselines --> B1["《框架方案与 PRD》<br>产品定位、三栏设计、多 Agent 范式"]
    Baselines --> B2["《实施计划》<br>工程选型、初始 DDL、流水线基线"]
    Baselines --> B3["《全面后续研发与演进计划》<br>Phase 0~3 基础功能交付矩阵"]

    Milestones --> M1["《设计文档与代码差异核对报告》<br>v0.2.0 差异复核与补齐"]
    Milestones --> M2["《代码优化实施与量测报告》<br>IPC 构建器重构、参数结构体精简"]
    Milestones --> M3["《遗留命令处置与图库UI实施方案》<br>后端命令清点、资产图库建设"]
    Milestones --> M4["《不足修正方案与验证门》<br>Tiptap 钉版、CI 护栏、版本阶梯"]
    Milestones --> M5["《作品导入优化与AI全域提炼升级报告》<br>EPUB/TXT 导入解耦、6 层自愈提炼"]

    Remediation --> R1["《Easy-writing 审校报告 2026-10-18》<br>外部高水准第三方系统审校意见"]
    Remediation --> R2["《Easy-writing 审校整改方案》<br>P0~P2 13项缺陷彻底修复与回归验证"]
    Remediation --> R3["《Easy-writing 审校报告-第三方》<br>v0.3.5 外部静态审校评分 (7.4/10)"]
    Remediation --> R4["《第三方审校整改闭环与实施报告》<br>切章丢稿防线、AI 提炼哈希重试、CSP 安全"]
    Remediation --> R5["《Easy-writing 审校报告-第三方 02》<br>v0.3.6 二轮审校：AI 提炼全链路、切章异步锁、Win Release"]

    Operations --> O1["《提交流程》<br>GitHub / CNB 双远程与隔离 worktree"]
    Operations --> O2["《双远程发布流程》<br>版本晋级、多端构建、双平台 Release SOP"]
    Operations --> O3["《目录架构与数据分布地图》<br>各目录职责、测试数据生命周期、缓存去留"]

    Docs --> Illustrations["🖼️ 架构与流程图示"]
    Illustrations --> I1["系统架构<br>分层拓扑与数据流"]
    Illustrations --> I2["AI 提炼 6 层自愈闭环<br>提炼 · 冲突 · 采纳 · 原子写"]
```

---

## 二、 架构与流程图示

> 两张图均为自包含 HTML（内联 SVG + CSS），可直接在浏览器打开；下方嵌入 PNG 预览以适配 Markdown 渲染。源文件与预览图都位于本目录。

### 1. 系统架构 · 分层拓扑与数据流

[![Easy-writing 系统架构](./images/diagrams/system-architecture.png)](./system-architecture.html)

界面层（Leptos WASM + Tiptap）经 Tauri IPC 调用 Rust 服务层；内容服务、AI 网关与 Agent 调度、WebDAV 同步分别落到 SQLite 单库 / 系统钥匙串，以及外部 LLM / WebDAV。焦橙只标记 AI 网关这一焦点路径。

- 源文件：[`system-architecture.html`](./system-architecture.html)
- 预览图：[`images/diagrams/system-architecture.png`](./images/diagrams/system-architecture.png)

### 2. AI 提炼 · 6 层自愈闭环

[![AI 提炼 6 层自愈闭环](./images/diagrams/ai-extraction-flow.png)](./ai-extraction-flow.html)

正文触发本章提炼 → 并行 Agent 与 6 层自愈解析 → 设定冲突判定 → 冲突提示卡裁决 → 候选池逐条裁决 → `setting_tx` 原子写（词库联动、留档回滚）→ 设定 / 词库 / 关系网 / 章纲更新。

- 源文件：[`ai-extraction-flow.html`](./ai-extraction-flow.html)
- 预览图：[`images/diagrams/ai-extraction-flow.png`](./images/diagrams/ai-extraction-flow.png)

---

## 三、 文档清单与速查矩阵

| 文档名称 | 类型与生命周期 | 适用版本 / 基线 | 核心内容与关注点 | 关联代码模块 |
|---|:---:|:---:|---|---|
| [**框架方案与 PRD**](./Easy-writing%20·%20中长篇小说工作台%20框架方案与%20PRD.md) | 规划基线（已封存） | v0.1.0 立项基线 | 三栏工作台、左栏四类设定、右栏卷章树、写作助手严格模式、WebDAV 全库备份与图片增量机制 | `frontend/`, `src-tauri/` |
| [**实施计划**](./Easy-writing%20·%20实施计划.md) | 工程基线（已封存） | v0.1.0 架构基线 | Tauri 2 + Leptos 0.7 + Tiptap 2 技术选型、初始 DDL、4 阶段排期与时序图 | `Cargo.toml`, `src-tauri/migrations/` |
| [**全面后续研发与演进计划**](./Easy-writing%20·%20小说工作台%20全面后续研发与演进计划.md) | 里程碑记录（已封存） | Phase 0 ~ Phase 3 | 深色模式、Bubble 菜单、章节快照、设定改动留档、虚拟滚动（`volume_list.rs`）、Canvas 2D 力导向图谱 | `frontend/src/components/` |
| [**设计文档与代码差异核对报告**](./设计文档与实际代码差异核对报告.md) | 专项核对与修复报告 | v0.2.0 | 梳理 PRD 与真实代码差异，修复 `restore.rs` 补图列名、对话记录落库与模型拉取 | `src-tauri/src/sync/restore.rs`, `db/chat.rs` |
| [**代码优化实施与量测报告**](./代码优化实施与量测报告.md) | 架构重构量测 | v0.2.0 → v0.3.0 | 废除 79 个 IPC 参数结构体改用链式构建器、db mapper 集中消重、测试覆盖补齐 | `frontend/src/tauri_api/`, `src-tauri/src/db/` |
| [**遗留命令处置与图库UI实施方案**](./遗留命令处置与图库UI实施方案.md) | 特性建设报告 | v0.3.0 | 88 个后端命令对账、删除死命令、建立命令预留机制、落地资产图库 UI 与孤立图片对账 | `frontend/src/components/editor/asset_gallery.rs` |
| [**修正方案 · 不足补齐与验证门**](./修正方案%20·%20不足补齐与验证门.md) | 质量与护栏方案 | v0.3.0 → v0.3.3 | 消除 Tiptap 双实例错配（钉死 v2）、建立 GitHub Actions CI、保存状态机消除竞态、V002 迁移阶梯 | `package.json`, `.github/workflows/ci.yml` |
| [**作品导入优化与AI全域提炼升级报告**](./作品导入优化与AI全域提炼自修复升级报告.md) | 核心特性升级 | v0.3.3 → v0.3.4 | 导入引擎解耦（common/text/epub/db）、分卷手风琴与即时更名、6 层自修复提炼、全域八大实体联动 | `src-tauri/src/import/`, `src-tauri/src/agent/` |
| [**Easy-writing 审校报告 2026-10-18**](./Easy-writing%20审校报告%202026-10-18.md) | 外部审计原始文档 | 2026-10-18 | 外部专家对仓库 README 与实施计划深度审校提出的 13 条意见（含 5 项致命设计隐患） | 全项目 |
| [**Easy-writing 审校整改方案**](./Easy-writing%20审校整改方案.md) | 整改与验收结论 | v0.3.4 (100% 达标) | 逐一攻克切章竞态、提炼更新误杀、WebDAV 恢复保护、图片相对协议、原子上传等 13 项隐患 | `app_shell.rs`, `extraction.rs`, `restore.rs` |
| [**Easy-writing 审校报告-第三方**](./Easy-writing%20审校报告-第三方.md) | 外部静态审校报告 | v0.3.5 (7.4 / 10) | 外部专家对 v0.3.5 源码静态审校，指出切章丢稿控制流漏洞、AI 提炼哈希锁死、CSP 缺失等要害 | `frontend/`, `src-tauri/` |
| [**第三方审校整改闭环与实施报告**](./Easy-writing%20审校整改闭环方案与实施报告-第三方反馈.md) | 专项重构与防御闭环 | v0.3.5 (100% 修复) | SaveOutcome 状态机、非 saved 切章全拦截、AI 提炼哈希重试、章节梗概去重、远程 HTTPS 门禁与 CSP | `save_state.rs`, `extraction.rs`, `gateway.rs` |
| [**Easy-writing 审校报告-第三方 02**](./Easy-writing%20审校报告-第三方%2002.md) | 外部二轮审校报告 | v0.3.6 | 外部对 v0.3.6 交付审校：AI 提炼全链路保护、切章异步锁、Windows Release 测试失败、删除数据库检查 | `extraction.rs`, `chapter_list.rs`, `package.json` |
| [**提交流程**](./submission-process.md) | 协作运维规范 | 日常开发规范 | GitHub 主目录提交与 CNB `.cnb-worktree` 提交身份隔离、cherry-pick 重放流程 | `.git/worktrees/` |
| [**双远程发布流程**](./dual-remote-release-flow.md) | 版本发布 SOP | 发版运维规范 | 版本号 5 处晋级、自动化测试、桌面端打包、双端代码与 Tag 推送、GitHub & CNB 双端 Release 挂载 | `release-packages/` |
| [**目录架构与数据分布地图**](./目录架构.md) | 工程结构规范（持续维护） | 日常开发规范 | 顶层目录职责、测试数据生命周期（仓库内不落测试数据）、`target/` 各构建目标去留、活库路径与清理记录 | 全项目 |
| [**系统架构图**](./system-architecture.html) | 架构图示（HTML） | 2026-12-04 | 九节点分层拓扑：界面层、Tauri IPC、内容服务 / AI 网关 / WebDAV 同步、本地存储与外部服务；含调用 / 异步 / 外链三类箭头 | `frontend/src/app.rs`, `src-tauri/src/lib.rs` |
| [**AI 提炼流程图**](./ai-extraction-flow.html) | 流程图示（HTML） | 2026-12-04 | 提炼 6 层自愈闭环：并行 Agent、冲突裁决、候选采纳、`setting_tx` 原子写与全域联动 | `agent/extraction.rs`, `commands/ai_cmd.rs`, `db/setting_tx.rs` |
| [**功能需求 FR 与 MIT 公理设计分析**](./Easy-writing%20功能需求FR与MIT公理设计分析.md) | 架构分析（持续维护） | V0.3.8 实证版 | 46 条 FR 提取、17×17 FR–DP 设计矩阵、下三角解耦收敛论证 | `db/setting_tx.rs`, `db/setting_view.rs` |
| [**实现地图**](./architecture/IMPLEMENTATION_MAP.md) | 工程索引（持续维护） | 2026-12-01 | 「做什么用哪个」的唯一实现表与对应机器检查位置 | 全项目 |
| [**架构决策记录（ADR）**](./architecture/ARCHITECTURE_DECISIONS.md) | 决策档案 | 持续维护 | 词库联动下沉、正文格式统一等架构决策及代价记录 | `db/`, `import/`, `shared-types/` |
| [**架构熵治理对比报告**](./architecture/ENTROPY_REPORT.md) | 重构报告 | 2026-12-01 | 架构熵治理前后对比、已收敛实现与消除的重复份数 | 全项目 |
| [**架构熵治理任务池**](./architecture/ARCHITECTURE_TASK_POOL.md) | 重构台账 | 2026-12-01 | 按热点与风险排序的架构熵治理清单 | 全项目 |
| [**外部验收与人工事项**](./architecture/EXTERNAL_ACCEPTANCE.md) | 验收清单 | 持续维护 | 代码签名/公证、GUI 与真实服务端人工验收步骤与证据要求 | `.github/workflows/release.yml` |
| [**UI/UX 液态玻璃重构方案**](./UI_UX_液态玻璃与液态模糊重构方案.md) | 设计方案 | 0.3.9–0.3.10 | 双背景模式、材质令牌、无障碍降级与纸面高不透明规范 | `frontend/styles/`, `js/src/liquid-glass.js` |
| [**代码减半计划**](./代码减半计划.md) / [**最终报告**](./代码减半最终报告.md) | 收敛方案与报告 | 0.3.9 | 代码量基线口径（被 `scripts/count-lines.mjs` 与 CI 引用）与收敛结果 | `scripts/count-lines.mjs` |
| [**性能与体积优化报告**](./性能与体积优化报告.md) | 优化报告 | 0.3.9 | WASM/原生体积压缩、FTS5 contentless（V011）、备份批量 PROPFIND | `Cargo.toml`, `migrations/` |
| [**V0.3.8 可靠性与发布验收档案**](./V0.3.8_RELEASE_ACCEPTANCE.md) | 发布验收（归档） | v0.3.8 | 含迁移回滚（[迁移与回滚](./V0.3.8_MIGRATION_AND_ROLLBACK.md)）、[可靠性基线](./V0.3.8_RELIABILITY_BASELINE.md)、[测试矩阵](./V0.3.8_TEST_MATRIX.md)、[发布说明](./V0.3.8_RELEASE_NOTES.md) 与 [P0](./V0.3.8_P0_REPORT.md)/[P1](./V0.3.8_P1_REPORT.md)/[P2](./V0.3.8_P2_REPORT.md) 报告 | `.github/workflows/release.yml` |
| [**契约规范指南**](../CONTRACT_SPEC_GUIDELINES.md) | 现行规范 | 26.1228.a | 跨边界契约、SSOT 与自动化护栏矩阵 | 全项目 |
| [**实现哲学**](../IMPLEMENTATION_PHILOSOPHY.md) | 现行规范 | 26.1228.a | 零丢稿、原子性、显式失败、安全边界与测试验证原则 | 全项目 |
| [**模块化设计哲学**](../MODULAR_DESIGN_PHILOSOPHY.md) | 现行规范 | 26.1228.a | 分层依赖、下三角解耦原则、模块职责与扩展路径 | 全项目 |

---

## 四、 版本演进与文档脉络

```
立项初期 (2026-10-14)
   ├─ 《框架方案与 PRD》 ─────────── 确立单机、三栏、多 Agent、设定自生长核心范式
   └─ 《实施计划》 ───────────────── 确定 Tauri 2 + Leptos 0.7 + Tiptap 2 技术栈与初始基线

功能交付阶段 (2026-10-14 ~ 15)
   ├─ 《全面后续研发与演进计划》 ── 记录 Phase 0~3 基础功能交付
   └─ 《设计文档与实际代码差异报告》─ 消除文档宣称与代码实现的空洞，补齐对话与模型拉取

架构重构与特性落地 (2026-10-16)
   ├─ 《代码优化实施与量测报告》 ── 删除 79 个 IPC 结构体，统一 invoke 构建器
   ├─ 《遗留命令处置与图库UI方案》 ─ 梳理 88 命令，落地资产图库与对账
   ├─ 《提交流程》 ──────────────── 规范 GitHub 与 CNB 双远程独立身份与 worktree
   └─ 《双远程发布流程》 ────────── 规范跨平台桌面应用 Release 发布 SOP

深度稳定性与能力扩展 (2026-10-17)
   ├─ 《不足修正方案与验证门》 ──── 钉死 Tiptap v2 单一实例，建立 CI 与保存状态机
   └─ 《作品导入优化与提炼升级》 ── 解耦导入引擎，落地 EPUB 导入与 6 层自愈 AI 提炼

安全加固与版本演进 (2026-10-18 ~ 2026-12-28)
   ├─ 《Easy-writing 审校报告》 ─── 历史高水准系统审校意见
   ├─ 《Easy-writing 审校整改方案》─ 13 项缺陷 100% 修复（切章 await、WebDAV 安全门、图片相对协议）
   ├─ 《Easy-writing 审校报告-第三方》 ─ 外部静态代码审校（7.4分，深挖切章丢稿控制流）
   ├─ 《第三方审校整改闭环与实施报告》 ─ P0 切章丢稿状态机、AI 哈希重试、CSP 安全全面闭环
   ├─ 《Easy-writing 审校报告-第三方 02》 ─ 二轮审校整改（AI 提炼全链路保护、切章异步锁、Win Release 修复）
   ├─ V0.3.8 可靠性与验收档案 ────── 迁移/回滚、测试矩阵、P0–P2 报告、Release Acceptance
   ├─ 架构熵治理与代码减半（0.3.9）── ADR、实现地图、FTS5 contentless（V010–V011）、液态玻璃重构
   ├─ Apple Liquid Glass（0.3.10）── 双材质玻璃令牌与指针追踪微引擎
   ├─ Folio 写作台与新版本号（26.1228.a）── 古典油画 + 暖炭灰毛玻璃、`yy.xxxx.q` 版本规范
   └─ 《CONTRACT_SPEC_GUIDELINES / IMPLEMENTATION_PHILOSOPHY / MODULAR_DESIGN_PHILOSOPHY》 ─ 现行工程规范三件套
```

---

## 五、 文档维护与协同规范

为杜绝“文档滞后于代码”、“文档彼此矛盾”与“跨平台不兼容”问题，请遵守以下维护准则：

1. **跨平台兼容与命名规范**：
   - 严禁在文件名中使用冒号（`:`）、反斜杠（`\`）等 Windows 文件系统非法字符（如原审校报告文件名中冒号已被修正为连字符 `2026-10-18`）；
   - 文件统一采用 UTF-8 编码与 LF 换行符。
2. **敏感信息脱敏保护**：
   - 文档与示例命令中严禁出现个人真实邮箱（如 QQ、163 等），统一脱敏为 `user@example.com` 或 `developer`；
   - 严禁在文档中硬编码 API Token、WebDAV 密码等凭据。
3. **基线封存与增量原则**：
   - 初始立项方案（如 PRD 与《实施计划》）作为**设计基线**予以标注封存，不再对历史正文进行频繁改写；
   - 实际特性的增删与重构统一记录于根目录 [CHANGELOG.md](../CHANGELOG.md)；有重大技术攻关时编写专项技术实施报告。
4. **代码与文档事实同步**：
   - 数据库 Schema 演进必须与 `src-tauri/migrations/` 迁移脚本一一对应（由 `scripts/check-docs-schema.mjs` 守护）；
   - IPC 命令变动必须同步 `src-tauri/tests/command_key_sweep.rs` 与 `src-tauri/tests/ipc_argcase.rs`；
   - 文档宣称的性能指标必须附带真实数据或复现条件（如“274 万字《绍宋》473 章实测”）。
