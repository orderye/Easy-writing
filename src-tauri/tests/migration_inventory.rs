//! 迁移四步的机器护栏。
//!
//! 文档要求新增迁移必须同时完成：SQL 文件、`init_db` 引用、`BASELINE_VERSION`、
//! `migration_ladder` fixture。这里把前三步变成可执行检查；ladder 的数据保留
//! 行为仍由 `migration_ladder.rs` 的真实升级用例验证。

use std::path::Path;

#[test]
fn migration_files_are_contiguous_and_referenced_by_init_db() {
    let migrations_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("migrations");
    let mut files: Vec<(i64, String)> = std::fs::read_dir(&migrations_dir)
        .unwrap()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            if !name.ends_with(".sql") {
                return None;
            }
            let version: i64 = name
                .strip_prefix('V')?
                .split("__")
                .next()?
                .parse()
                .ok()?;
            Some((version, name))
        })
        .collect();
    files.sort_by_key(|(v, _)| *v);
    assert!(!files.is_empty(), "migrations 目录为空");

    // 1. 版本号从 1 连续到 BASELINE_VERSION，不能缺号/跳号。
    let baseline = easy_writing_lib::db::BASELINE_VERSION;
    let versions: Vec<i64> = files.iter().map(|(v, _)| *v).collect();
    assert_eq!(
        versions,
        (1..=baseline).collect::<Vec<_>>(),
        "迁移版本必须从 1 连续到 BASELINE_VERSION={baseline}"
    );

    // 2. 每个 SQL 文件都必须被 db/mod.rs 引用（否则文件存在但永远不会执行）。
    let init_src = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src/db/mod.rs"),
    )
    .unwrap();
    for (_, name) in &files {
        assert!(
            init_src.contains(&format!("include_str!(\"../../migrations/{name}\")")),
            "迁移 {name} 没有被 db/mod.rs 引用"
        );
    }
}

#[test]
fn baseline_version_matches_the_documented_baseline() {
    // 改 BASELINE_VERSION 时，必须同时扩展 migration_ladder 的升级用例；
    // 这里至少保证它与迁移文件集合一致，避免“文件加了但版本没加”。
    let migrations_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("migrations");
    let max = std::fs::read_dir(migrations_dir)
        .unwrap()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            name.strip_prefix('V')?
                .split("__")
                .next()?
                .parse::<i64>()
                .ok()
        })
        .max()
        .expect("没有迁移文件");
    assert_eq!(
        easy_writing_lib::db::BASELINE_VERSION,
        max,
        "BASELINE_VERSION 必须等于最大迁移版本"
    );
}
