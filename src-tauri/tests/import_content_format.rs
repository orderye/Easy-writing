//! 导入正文的格式契约。
//!
//! `chapter.content` 的唯一合法格式是 Tiptap JSON。历史上导入写 `<p>…</p>` HTML，
//! 编辑器 `set_content` 的 `JSON.parse` 失败，导入的章节打开是空白；
//! 导出把这些章节标成 `degraded`；批量替换直接跳过。本测试钉住：
//! 导入 → 落库 → 导出解析 全程都是 JSON，且特殊字符不丢。

mod common;

use easy_writing_lib::export::doc::parse_chapter;
use easy_writing_lib::import::text::parse_import_document;
use easy_writing_lib::text_metrics::{plain_char_count, tiptap_json_char_count};

#[test]
fn imported_chapter_content_is_tiptap_json_not_html() {
    let raw = "第一章 开端\n第一段：他说\"走吧\"。\n第二段：C:\\path\\to\\file";
    let preview = parse_import_document("测试作品.txt", raw);
    let chapter = &preview.volumes[0].chapters[0];

    assert!(
        !chapter.content.contains("<p>"),
        "导入不应再写 HTML：{}",
        chapter.content
    );

    let doc: serde_json::Value =
        serde_json::from_str(&chapter.content).expect("导入正文必须是合法 JSON");
    assert_eq!(doc["type"], "doc");
    let paragraphs = doc["content"].as_array().expect("doc.content 应为数组");
    assert_eq!(paragraphs.len(), 2, "两段正文应对应两个 paragraph 节点");

    // 序列化器负责转义，文本内容必须原样保留。
    let first = paragraphs[0]["content"][0]["text"].as_str().unwrap();
    assert_eq!(first, "第一段：他说\"走吧\"。");
    let second = paragraphs[1]["content"][0]["text"].as_str().unwrap();
    assert_eq!(second, "第二段：C:\\path\\to\\file");
}

#[test]
fn imported_json_is_readable_by_export_without_degraded_fallback() {
    let raw = "第一章\n第一段。\n\n第二段。";
    let preview = parse_import_document("书.txt", raw);
    let chapter = &preview.volumes[0].chapters[0];

    let parsed = parse_chapter(&chapter.content, &chapter.content_plain);
    assert!(!parsed.degraded, "JSON 正文不应再走纯文本降级");
    assert_eq!(parsed.blocks.len(), 2);
    assert_eq!(
        parsed.char_count,
        tiptap_json_char_count(&chapter.content).unwrap()
    );
}

#[test]
fn import_preview_word_count_matches_editor_semantics() {
    // 段内空格与标点都要算进去；只去掉段落分隔符。
    let raw = "第一章\n他 说了一句话。\n第二 段有两处空格。";
    let preview = parse_import_document("字数.txt", raw);
    let chapter = &preview.volumes[0].chapters[0];

    let json_count = tiptap_json_char_count(&chapter.content).unwrap();
    assert_eq!(chapter.word_count as i64, json_count);
    assert_eq!(
        chapter.word_count as i64,
        plain_char_count(&chapter.content_plain)
    );
    // 旧实现会因两个空格少算 2 字。
    assert_eq!(json_count, 18);
}

#[test]
fn fullwidth_indentation_is_trimmed_consistently_in_count_and_json() {
    // 中文稿常见全角空格缩进。旧实现 plain 不 trim、JSON trim，
    // 预览字数会多算缩进，打开后保存就跳变。
    let raw = "\u{3000}\u{3000}第一段\n\u{3000}\u{3000}第二段";
    let preview = parse_import_document("缩进.txt", raw);
    let chapter = &preview.volumes[0].chapters[0];

    assert!(!chapter.content_plain.contains('\u{3000}'));
    assert_eq!(
        chapter.word_count as i64,
        tiptap_json_char_count(&chapter.content).unwrap()
    );
    assert_eq!(chapter.word_count, 6);
}

#[test]
fn degraded_export_uses_the_same_plain_count() {
    // 历史 HTML/纯文本章节：导出降级路径的字数也必须与统一口径一致。
    let parsed = parse_chapter("<p>旧数据</p>", "旧 数据\n\n第二段");
    assert!(parsed.degraded);
    assert_eq!(parsed.char_count, plain_char_count("旧 数据\n\n第二段"));
    assert_eq!(parsed.char_count, 7);
}

#[test]
fn commit_import_persists_json_content() {
    let dir = common::temp_dir("import_content_format");
    let pool = easy_writing_lib::db::init_db(dir).unwrap();
    let mut conn = pool.get().unwrap();

    let raw = "第一章 初现\n正文第一段。\n正文第二段。";
    let preview = parse_import_document("落库测试.txt", raw);
    let novel =
        easy_writing_lib::import::db::commit_import_novel(&mut conn, None, preview).unwrap();

    let (content, plain): (String, String) = conn
        .query_row(
            "SELECT content, content_plain FROM chapter WHERE novel_id = ?1 LIMIT 1",
            [&novel.id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();

    let doc: serde_json::Value = serde_json::from_str(&content).expect("落库正文必须是 JSON");
    assert_eq!(doc["type"], "doc");
    assert!(!content.contains("<p>"));
    assert!(plain.contains("正文第一段"));
    assert!(!parse_chapter(&content, &plain).degraded);
}
