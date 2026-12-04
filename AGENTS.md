# AGENTS.md

本仓库是 **Easy-writing · 中长篇小说工作台**：Tauri 2（Rust 后端 `src-tauri/` + Leptos WASM 前端 `frontend/`）+ SQLite + Tiptap。

## 接需求前先读

1. **[Docs/architecture/IMPLEMENTATION_MAP.md](Docs/architecture/IMPLEMENTATION_MAP.md)** —— 「做什么用哪个」的权威实现表。**表里已有标准实现就复用，不要另写一份。**
2. [Docs/architecture/ARCHITECTURE_DECISIONS.md](Docs/architecture/ARCHITECTURE_DECISIONS.md) —— 为什么这样分层、哪些方案被拒绝。

## 不变量由测试守护，不要写回本文件

正文格式、字数口径、设定写入入口、命令注册、共享结构、事务边界、迁移表登记，都由 `cargo test` 的源码扫描或回滚用例拦住；每条的「唯一实现 + 检查位置」见 IMPLEMENTATION_MAP 的「说明 / 检查」列。新增同类规则时写测试，不要把规则堆到这里。

## 验证

```bash
pnpm test
cargo test -p easy-writing-core -p easy-writing-frontend -p shared-types
cargo check --target wasm32-unknown-unknown -p easy-writing-frontend
cargo clippy --workspace --all-targets -- -D warnings
node scripts/check-version.mjs
node scripts/check-docs-schema.mjs
node scripts/check-docs-links.mjs
```

## 安全

- 不接触用户真实数据库 / 真实 WebDAV 目录；测试一律用系统临时目录。
- 不把 API Key、WebDAV 密码、正文写入日志或文档。
- 恢复类改动必须先预检、失败能回滚，不得把失败吞成成功。