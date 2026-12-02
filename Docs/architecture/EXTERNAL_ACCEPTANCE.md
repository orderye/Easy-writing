# 外部验收与人工事项（C 类）

> 这些事项无法由代码仓库内的 Agent 单独闭环：需要证书、GUI、真实服务账号或
> 人工判断。本文件给出**可执行的验收步骤与证据要求**，避免把「没做」写成「已完成」。

## 1. macOS / Windows 代码签名与公证

**为什么不能自动完成**：需要 Apple Developer ID 证书、Windows PFX 及对应 CI secrets；
本地没有证书，也不能代替真实签名。

**需要提供**：
- macOS：`APPLE_CERTIFICATE`、`APPLE_CERTIFICATE_PASSWORD`、`APPLE_SIGNING_IDENTITY`、`APPLE_ID`、`APPLE_PASSWORD`、`APPLE_TEAM_ID`（按 `release.yml` 实际变量名）。
- Windows：`WINDOWS_CERTIFICATE`、`WINDOWS_CERTIFICATE_PASSWORD`（或项目当前使用的 secrets 名）。

**验收证据**：
- CI release job 中签名步骤为 `success`，不是 `skipped`；
- `codesign --verify --deep --strict`（macOS）与 `signtool verify /pa`（Windows）通过；
- 安装包在干净机器上无「未识别开发者」拦截。

**在完成前**：`release.yml` 继续 `draft + prerelease`，不得把草稿改成正式发布。

## 2. 真机安装冒烟

**范围**：macOS Apple Silicon / Intel、Windows x64。

**步骤**：
1. 在隔离机器/临时用户下安装；
2. 首次启动不连接真实用户库，使用临时 `app_data_dir`；
3. 新建作品 → 写一章 → 保存 → 重启 → 内容仍在；
4. 导入 TXT/EPUB → 打开导入章节（重点：不能空白）→ 保存；
5. 导出 txt/docx/epub → 能被对应阅读器打开；
6. WebDAV 备份 → 删除本地库副本 → 恢复 → 数据/图片完整；
7. 卸载/重装，确认钥匙串引用与数据库不被误删。

**证据**：每平台一段录屏或截图 + 版本号 + commit hash，写进 `Docs/` 发布验收报告。

## 3. README 功能截图

当前 7 个截图位为占位图（见 `README.md` 截图表）。需要人工在真实数据/脱敏数据上截取：

- `writing-workbench.png`
- `settings-panel.png`
- `ai-polish-diff.png`
- `conflict-card.png`
- `extraction-panel.png`
- `character-graph.png`
- `webdav-backup.png`

放到 `Docs/images/screenshots/`，按 `README-SCREENSHOTS.md` 规格命名；不得包含真实作者正文、API Key、WebDAV 地址或密码。

## 4. 性能门禁基线

**现状**：CI 只跑 `perf_benchmark`，阈值 `EW_PERF_GATE_MS=500` 是粗门槛；
`migration_perf` 未接入 CI。

**待做**：
1. 在 GitHub runner 上连续跑 3 次：
   ```bash
   cargo test -p easy-writing-core --test perf_benchmark -- --ignored --nocapture
   ```
2. 记录每项 P50/P95；根据分布设置阈值，而不是用开发机数字。
3. 决定是否把 `migration_perf` 接入 performance job。

**本地参考**不能替代 runner 基线；如果记录，请标注机器、磁盘、commit。

## 5. 商业 WebDAV 兼容性

**需要账号**：坚果云、Nextcloud、群晖等至少各一个测试账号（不能用生产账号）。

**验收**：
- https 地址 + 应用密码；
- 备份/列举/下载/恢复；
- 中文文件名、深层目录、403/429/超时错误提示；
- 恢复后本机设置保留、图片完整；
- 日志中无明文密码。

## 6. 发布决策

本仓库当前版本仍是 `0.3.8`；本批是内部治理改动，没有自动升版本。
若要发版，需要单独执行：

1. 5 个 manifest + `Cargo.lock` 版本晋级；
2. `CHANGELOG.md` 增加条目；
3. tag `vX.Y.Z`；
4. GitHub/CNB 双端 Release 与安装包；
5. 完成签名与真机验收后才取消 draft。
