//! 架构护栏：用源码扫描钉住「只能存在一份实现」的规则。
//!
//! 这些测试不验证业务行为，而是防止某条已经收敛的规则被下一个人
//! 在别处重新实现一遍。失败信息会直接指出违规文件。

use std::path::{Path, PathBuf};

fn rust_sources() -> Vec<PathBuf> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().map(|e| e == "rs").unwrap_or(false) {
                out.push(path);
            }
        }
    }
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    walk(&src, &mut files);
    files
}

fn relative(path: &Path) -> String {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    path.strip_prefix(src)
        .unwrap()
        .to_string_lossy()
        .replace('\\', "/")
}

#[test]
fn word_count_has_a_single_implementation() {
    // 字数口径只允许在 text_metrics.rs 里定义。
    // 旧代码在 import/common.rs 与 export/doc.rs 各写了一套
    // `chars().filter(|c| !c.is_whitespace()).count()`。
    let mut offenders = Vec::new();
    for file in rust_sources() {
        let rel = relative(&file);
        if rel == "text_metrics.rs" {
            continue;
        }
        let text = std::fs::read_to_string(&file).unwrap();
        // 去掉注释与所有空白后再匹配，避免多行链式写法绕过。
        let code: String = text
            .lines()
            .map(|line| line.split("//").next().unwrap_or(""))
            .collect::<Vec<_>>()
            .join("")
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        // 不绑定变量名：filter(|ch| ...) / filter(char::is_whitespace) 都算。
        if code.contains("is_whitespace()).count()") {
            offenders.push(rel);
        }
    }
    assert!(
        offenders.is_empty(),
        "发现第二套字数算法：{offenders:?}。请改用 crate::text_metrics"
    );
}

#[test]
fn import_content_is_always_tiptap_json() {
    // 导入是唯一会批量写 chapter.content 的地方；它必须直接写 JSON，
    // 不能先写 HTML 再指望编辑器兼容。
    let common = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src/import/common.rs"),
    )
    .unwrap();
    assert!(
        common.contains("paragraphs_to_tiptap_json"),
        "导入正文必须由 paragraphs_to_tiptap_json 生成"
    );
    assert!(
        !common.contains("format_paragraphs_to_html"),
        "旧的 HTML 导入实现仍在"
    );

    // import 目录下任何文件都不得再拼 <p> HTML。
    let import_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/import");
    for entry in std::fs::read_dir(import_dir).unwrap().flatten() {
        let path = entry.path();
        if path.extension().map(|e| e == "rs").unwrap_or(false) {
            let text = std::fs::read_to_string(&path).unwrap();
            assert!(
                !text.contains("<p>{}</p>") && !text.contains("push_str(\"<p>"),
                "{} 仍在生成 HTML 正文",
                path.display()
            );
        }
    }
}
