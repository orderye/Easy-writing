//! 字数口径的唯一实现。
//!
//! 应用内状态栏、导出摘要、导入预览、批量替换必须对同一段正文给出同一个数。
//! 历史上有三套算法：
//! - 编辑器：Tiptap `CharacterCount.characters()`（文本字符 + 叶节点，无块分隔符）；
//! - 导入：`chars().filter(!whitespace).count()`（连段内空格一起删掉）；
//! - 导出降级：又是非空白字符数。
//!
//! 结果作者看到的是「导入 100 字，打开后保存变 103 字」「导出说 99，状态栏说 101」。
//! 这里把两条口径钉死：
//!
//! - [`tiptap_char_count`]：与编辑器完全一致，用于 JSON 正文；
//! - [`plain_char_count`]：纯文本按「去掉段落分隔符后的字符数」计，
//!   用于导入预览与无法解析 JSON 的历史章节。段内空格**保留**，
//!   因为编辑器里的文本节点包含它们。

use serde_json::Value;

/// 节点类型 → 结构类别。
///
/// 之所以要显式列出而不是「有 content 就当容器」：
/// ProseMirror 里**空段落**的 JSON 是 `{"type":"paragraph"}`（没有 content），
/// 按 content 判断会把它误当成叶节点而多算 1 字。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NodeKind {
    Text,
    /// 叶节点：贡献 1 个字符（图片 / 硬换行 / 分割线）。
    Leaf,
    Container,
}

fn kind_of(node_type: &str) -> NodeKind {
    match node_type {
        "text" => NodeKind::Text,
        "image" | "hardBreak" | "horizontalRule" => NodeKind::Leaf,
        // 未知类型按容器处理：少算总比多算好，且我们只支持本应用自己的 schema。
        _ => NodeKind::Container,
    }
}

/// 按应用口径统计 Tiptap 文档字数：文本字符数之和 + 叶节点个数。
///
/// 等价于 `editor.storage.characterCount.characters()`：
/// `textBetween(0, size, undefined, ' ')` 不插入块分隔符，叶节点计 1。
pub fn tiptap_char_count(doc: &Value) -> i64 {
    count_node(doc)
}

fn count_node(node: &Value) -> i64 {
    let Some(map) = node.as_object() else {
        return 0;
    };
    let node_type = map.get("type").and_then(|t| t.as_str()).unwrap_or("");
    match kind_of(node_type) {
        NodeKind::Text => map
            .get("text")
            .and_then(|t| t.as_str())
            .map(|s| s.chars().count() as i64)
            .unwrap_or(0),
        NodeKind::Leaf => 1,
        NodeKind::Container => map
            .get("content")
            .and_then(|c| c.as_array())
            .map(|arr| arr.iter().map(count_node).sum())
            .unwrap_or(0),
    }
}

/// 纯文本字数：字符数减去段落分隔符（`\n` / `\r`）。
///
/// 对应 Tiptap 的「文本节点字符数，不插入块分隔符」。段内空格要保留 ——
/// 旧实现把所有空白都删掉，`"他 说"` 会从 3 字变成 2 字。
pub fn plain_char_count(text: &str) -> i64 {
    text.chars().filter(|c| *c != '\n' && *c != '\r').count() as i64
}

/// 从 Tiptap JSON 字符串取字数；不是合法 `doc` 时返回 `None`。
pub fn tiptap_json_char_count(content: &str) -> Option<i64> {
    let parsed: Value = serde_json::from_str(content).ok()?;
    if parsed.get("type").and_then(|t| t.as_str()) != Some("doc") {
        return None;
    }
    Some(tiptap_char_count(&parsed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn counts_text_chars_and_leaf_nodes_like_tiptap() {
        let doc = json!({
            "type": "doc",
            "content": [
                { "type": "paragraph", "content": [
                    { "type": "text", "text": "他 说" },
                    { "type": "hardBreak" },
                    { "type": "text", "text": "好" }
                ]},
                { "type": "image", "attrs": { "src": "x.png" } }
            ]
        });
        // 他(1) + 空格(1) + 说(1) + hardBreak(1) + 好(1) + image(1)
        assert_eq!(tiptap_char_count(&doc), 6);
    }

    #[test]
    fn plain_text_keeps_inner_spaces_and_drops_only_paragraph_breaks() {
        assert_eq!(plain_char_count("他 说"), 3);
        assert_eq!(plain_char_count("第一段\n\n第二段"), 6);
        assert_eq!(plain_char_count("a\r\nb"), 2);
        assert_eq!(plain_char_count(""), 0);
    }

    #[test]
    fn non_doc_json_is_not_silently_counted() {
        assert_eq!(tiptap_json_char_count("{\"type\":\"paragraph\"}"), None);
        assert_eq!(tiptap_json_char_count("not json"), None);
        assert_eq!(
            tiptap_json_char_count(&json!({
                "type": "doc",
                "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": "正文" }] }]
            }).to_string()),
            Some(2)
        );
    }
}
