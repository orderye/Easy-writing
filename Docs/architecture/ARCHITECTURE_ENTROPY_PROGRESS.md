# 架构熵治理 · 进度

> 分支：`chore/architecture-entropy` · 起始 `main@8f5ab80` · 预算 7 批
> 详细任务见 [ARCHITECTURE_TASK_POOL.md](./ARCHITECTURE_TASK_POOL.md)，
> 决策见 [ARCHITECTURE_DECISIONS.md](./ARCHITECTURE_DECISIONS.md)。

## 基线（改动前）

| 检查 | 结果 | 备注 |
|---|---|---|
| `pnpm test:frontend` | 103/103 通过 | 2026-12-02 本地 |
| `pnpm test:scripts` | 31/31 通过 | 同上 |
| `cargo test -p easy-writing-core -p easy-writing-frontend -p shared-types` | 49 个测试 binary 全绿 | 用 `/tmp/ew-target` 绕开外置卷 I/O 挂起 |
| `cargo clippy --workspace --all-targets -- -D warnings` | 通过 | `CARGO_TARGET_DIR=/tmp/ew-target` |
| `cargo check --target wasm32-unknown-unknown -p easy-writing-frontend` | 通过 | CI 同类门禁 |

## 批次

| 批次 | 主题 | 提交 | 测试 | 状态 |
|---|---|---|---|---|
| B1 | 导入正文统一 JSON + 字数口径单一实现 | `61b6026` | import_content_format 5、architecture_guards 2、frontend 84 | 已完成 |
| B2 | 词库联动下沉 setting_tx + 入池规则 | `f191039` | lexicon_indexing 8 | 已完成 |
| B3 | 提炼结果收敛 shared-types，修章节栏静默失败 | `4f74f83` | outcome 单测 + 前端契约 | 已完成 |
| B4 | 命令自动发现 / 注册双向检查 / 备份表分类 | `196e93f` | ipc_argcase 6、inventory 6、manifest 1 | 已完成 |
| B5 | 多语句事务化 + 回收站恢复边界 | `08d01b8` | transaction_atomicity 6、novel_trash 8 | 已完成 |
| B6 | 前端保存/切章/工作区加载数据安全 | `2bef914` | frontend 88（含 data_safety_contract） | 已完成 |
| B7 | 独立审查 + 全量验证 + 实现地图 + Agent 实测 | `7d6c41e` + 本文档 | 见 ENTROPY_REPORT §七 | 已完成 |
| B8 | 设置键常量 + 跨语言校验 | 本轮收口 | `settings_keys_guard` 3 | 已完成 |
| B9 | 保存状态 String → 枚举 | 本轮收口 | wasm 编译 + `save_state` 单测 | 已完成 |
| B10 | 备份清单 v3（模板/聊天/冲突/统计） | 本轮收口 | `backup_integrity` 40 | 已完成 |
| B11 | 恢复保留全部本机设置 | 本轮收口 | `restore_safety` 新增用例 | 已完成 |
| B12 | Outline/Structure SSOT + 24 弹层 + 资产路径对齐 | 本轮收口 | `outline_ssot` / `modal_shell` / `asset_path_parity` | 已完成 |
| B13 | 文档回填 + 版本 lock 门禁 + sweep 覆盖 + 迁移护栏 + 主题/设置/回退 | 本轮收口 | `settings_keys_guard` / `migration_inventory` / `theme_and_settings` | 已完成 |
| B14 | 旧 HTML 字数、导入词库结果、词库优先级、Tiptap API 语义 | 本轮收口 | `data_safety_contract` / `lexicon_indexing` / `tiptap_api_semantics` | 已完成 |

## 摸底记录

### 热点（近 90 天提交次数，源码）

`lib.rs` 31 · `shared-types/src/lib.rs` 28 · `commands/mod.rs` 25 ·
`layout/app_shell.rs` 23 · `db/mod.rs` 20 · `state/mod.rs` 19 ·
`settings_panel/mod.rs` 14 · `commands/ai_cmd.rs` 13 · `volume_list.rs` 11 ·
`config_modal.rs` 11 · `agent/extraction.rs` 10 · `chapter_list.rs` 10。

热点中 `app_shell.rs`、`state/mod.rs`、`settings_panel/mod.rs`、`commands/mod.rs`
的测试主要是前端契约字符串扫描与命令键 sweep，缺少行为级测试；本轮改动前
按需为被改动的纯逻辑补测试，不做大规模 UI 重构。

### 现有机器护栏

- 版本一致性：`scripts/check-version.mjs`（CI `version` job）。
- 文档 Schema：`scripts/check-docs-schema.mjs`（CI `schema-docs` job）。
- IPC 参数命名：`tests/ipc_argcase.rs`；命令清单：`tests/ipc_command_inventory.rs`；
  参数键 sweep：`tests/command_key_sweep.rs`。
- 迁移阶梯：`tests/migration_ladder.rs`。
- 安全边界：`tests/security_boundaries.rs`、`tests/asset_protocol_scope.rs`。
- 性能粗门禁：`tests/perf_benchmark.rs`（`--ignored`，CI `performance` job）。

### 缺口（本轮要补的机器检查）

1. 迁移新增表与备份 `COUNTED_TABLES` 的一致性。
2. IPC 命令模块自动发现（不再依赖手写 `COMMAND_SOURCES` / 命令数常量）。
3. 词库入池规则只能存在于一个模块（源码扫描护栏）。
4. 字数统计只能来自一个模块（源码扫描护栏）。
