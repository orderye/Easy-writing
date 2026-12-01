//! 设置键的跨语言护栏。
//!
//! 键名写错在运行时只会静默回落到默认值，编译器不会报错。这里强制：
//! - 前端读写设置只能用 `shared_types::settings_keys` 常量；
//! - 后端出现的设置键字面量必须属于 `ALL_KEYS`（测试代码也一视同仁）。

use std::path::{Path, PathBuf};

fn js_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            js_files(&path, out);
        } else if path.extension().map(|e| e == "rs").unwrap_or(false) {
            out.push(path);
        }
    }
}

fn quoted_after(line: &str, marker: &str) -> Option<String> {
    let start = line.find(marker)? + marker.len();
    let tail = &line[start..];
    let end = tail.find('"')?;
    Some(tail[..end].to_string())
}

#[test]
fn frontend_uses_settings_key_constants_only() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../frontend/src");
    let mut files = Vec::new();
    js_files(&root, &mut files);

    let markers = ["read_setting(\"", "write_setting(\"", ".arg(\"key\", \""];
    let mut offenders = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        for (idx, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            for marker in markers {
                if let Some(key) = quoted_after(code, marker) {
                    offenders.push(format!(
                        "{}:{} 使用了裸字符串设置键 {key:?}",
                        file.display(),
                        idx + 1
                    ));
                }
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "前端设置键必须使用 shared_types::settings_keys：\n{}",
        offenders.join("\n")
    );
}

#[test]
fn backend_literal_settings_keys_are_known() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    js_files(&root, &mut files);

    let known: std::collections::BTreeSet<&str> =
        shared_types::settings_keys::ALL_KEYS.iter().copied().collect();
    let mut offenders = Vec::new();
    let markers = ["get_setting(conn, \"", "get_setting(&conn, \"", "set_setting(conn, \"", "set_setting(&conn, \""];
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        for (idx, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            for marker in markers {
                if let Some(key) = quoted_after(code, marker) {
                    if !known.contains(key.as_str()) {
                        offenders.push(format!(
                            "{}:{} 使用了未登记键 {key:?}",
                            file.display(),
                            idx + 1
                        ));
                    }
                }
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "后端设置键必须加入 shared_types::settings_keys::ALL_KEYS：\n{}",
        offenders.join("\n")
    );
}

#[test]
fn all_keys_are_unique_and_complete() {
    use std::collections::BTreeSet;
    let keys = shared_types::settings_keys::ALL_KEYS;
    let unique: BTreeSet<&&str> = keys.iter().collect();
    assert_eq!(unique.len(), keys.len(), "ALL_KEYS 存在重复键");

    for required in [
        shared_types::settings_keys::THEME,
        shared_types::settings_keys::DAILY_GOAL,
        shared_types::settings_keys::AUTO_EXTRACT,
        shared_types::settings_keys::CONFLICT_CHECK_ENABLED,
        shared_types::settings_keys::BACKUP_KEEP_RECENT,
        shared_types::settings_keys::EXTRACTION_MODE,
        shared_types::settings_keys::UPDATE_CHECK_URL,
        shared_types::settings_keys::AUTO_CHECK_UPDATE,
    ] {
        assert!(keys.contains(&required), "ALL_KEYS 缺少 {required}");
    }
}
