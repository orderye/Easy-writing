use super::mapper::{query_list, query_optional, CHAPTER_COLS, CHAPTER_HEADER_COLS};
use rusqlite::{params, Connection, Result};
use shared_types::{Chapter, ChapterHeader};
use uuid::Uuid;

fn map_chapter_header(row: &rusqlite::Row<'_>) -> Result<ChapterHeader> {
    Ok(ChapterHeader {
        id: row.get(0)?,
        novel_id: row.get(1)?,
        volume_id: row.get(2)?,
        title: row.get(3)?,
        summary: row.get(4)?,
        word_count: row.get(5)?,
        status: row.get(6)?,
        sort_order: row.get(7)?,
        updated_at: row.get(8)?,
        pov_character_id: row.get(9)?,
        story_time: row.get(10)?,
    })
}

fn map_chapter(row: &rusqlite::Row<'_>) -> Result<Chapter> {
    Ok(Chapter {
        id: row.get(0)?,
        novel_id: row.get(1)?,
        volume_id: row.get(2)?,
        title: row.get(3)?,
        summary: row.get(4)?,
        content: row.get(5)?,
        content_plain: row.get(6)?,
        word_count: row.get(7)?,
        status: row.get(8)?,
        extracted_hash: row.get(9)?,
        sort_order: row.get(10)?,
        pov_character_id: row.get(11)?,
        story_time: row.get(12)?,
        created_at: row.get(13)?,
        updated_at: row.get(14)?,
        deleted_at: row.get(15)?,
    })
}

pub fn create_chapter(
    conn: &Connection,
    novel_id: &str,
    volume_id: &str,
    title: &str,
    summary: &str,
) -> Result<Chapter> {
    let id = Uuid::new_v4().to_string();

    let max_order: i32 = conn.query_row(
        "SELECT COALESCE(MAX(sort_order), -1) FROM chapter WHERE volume_id = ?1 AND deleted_at IS NULL",
        params![volume_id],
        |row| row.get(0),
    ).unwrap_or(-1);

    conn.execute(
        "INSERT INTO chapter (id, novel_id, volume_id, title, summary, content, content_plain, word_count, status, sort_order)
         VALUES (?1, ?2, ?3, ?4, ?5, '{}', '', 0, 'draft', ?6)",
        params![id, novel_id, volume_id, title, summary, max_order + 1],
    )?;

    get_chapter(conn, &id).and_then(|opt| {
        opt.ok_or_else(|| rusqlite::Error::QueryReturnedNoRows)
    })
}

pub fn list_chapter_headers(conn: &Connection, volume_id: &str) -> Result<Vec<ChapterHeader>> {
    query_list(
        conn,
        &format!(
            "SELECT {} FROM chapter 
             WHERE volume_id = ?1 AND deleted_at IS NULL 
             ORDER BY sort_order ASC, created_at ASC",
            CHAPTER_HEADER_COLS
        ),
        params![volume_id],
        map_chapter_header,
    )
}

pub fn list_all_chapter_headers_for_novel(conn: &Connection, novel_id: &str) -> Result<Vec<ChapterHeader>> {
    query_list(
        conn,
        "SELECT c.id, c.novel_id, c.volume_id, c.title, c.summary, c.word_count, c.status, c.sort_order, c.updated_at, c.pov_character_id, c.story_time
         FROM chapter c
         LEFT JOIN volume v ON c.volume_id = v.id
         WHERE c.novel_id = ?1 AND c.deleted_at IS NULL
         ORDER BY COALESCE(v.sort_order, 0) ASC, c.sort_order ASC, c.created_at ASC",
        params![novel_id],
        map_chapter_header,
    )
}

/// 一次取出整部作品的章节**正文**，按卷序 → 章序排列。
///
/// 导出要用到正文（`content` / `content_plain`），而
/// `list_all_chapter_headers_for_novel` 只取表头。300 章的书逐章
/// `get_chapter` 就是 300 次往返，这里一次查询解决。
///
/// 排序与 `list_all_chapter_headers_for_novel` 保持一致，
/// 保证「目录里的顺序」与「导出的顺序」是同一个。
pub fn list_chapters_for_export(conn: &Connection, novel_id: &str) -> Result<Vec<Chapter>> {
    query_list(
        conn,
        "SELECT c.id, c.novel_id, c.volume_id, c.title, c.summary, c.content, c.content_plain,
                c.word_count, c.status, c.extracted_hash, c.sort_order, c.pov_character_id, c.story_time, c.created_at, c.updated_at, c.deleted_at
         FROM chapter c
         LEFT JOIN volume v ON c.volume_id = v.id
         WHERE c.novel_id = ?1 AND c.deleted_at IS NULL
         ORDER BY COALESCE(v.sort_order, 0) ASC, c.sort_order ASC, c.created_at ASC",
        params![novel_id],
        map_chapter,
    )
}

pub fn get_chapter(conn: &Connection, id: &str) -> Result<Option<Chapter>> {
    query_optional(
        conn,
        &format!(
            "SELECT {} FROM chapter WHERE id = ?1 AND deleted_at IS NULL",
            CHAPTER_COLS
        ),
        params![id],
        map_chapter,
    )
}

/// 保存章节正文（`content` 为 Tiptap JSON，`content_plain` 为其纯文本形态）。
///
/// 字数与纯文本**不信任调用方传入的值**，一律由服务端按 `content` 重算：
/// - `content` 是合法 Tiptap `doc` 时，字数走
///   [`crate::text_metrics::tiptap_json_char_count`]，纯文本走
///   [`crate::export::doc::tiptap_json_plain_text`]；
/// - 否则（历史 HTML、`{}` 占位等仅内部/测试路径）回退：字数按回退后的
///   纯文本计，纯文本保留调用方传入值。
///
/// `_word_count` 仅为保留既有调用签名，不再被使用 —— 字数口径只有
/// `text_metrics` 一份实现（见 AGENTS.md），IPC 入口另在命令层做严格校验
/// （`commands::validated_chapter_save`），这里的回退只服务于受信任的
/// 内部调用方与历史数据夹具。
pub fn save_chapter_content(
    conn: &Connection,
    id: &str,
    content: &str,
    content_plain: &str,
    _word_count: i32,
) -> Result<()> {
    let server_plain: String =
        crate::export::doc::tiptap_json_plain_text(content).unwrap_or_else(|| {
            content_plain.to_string()
        });
    let server_word_count: i32 = match crate::text_metrics::tiptap_json_char_count(content) {
        Some(n) => i32::try_from(n).unwrap_or(i32::MAX),
        None => {
            i32::try_from(crate::text_metrics::plain_char_count(&server_plain))
                .unwrap_or(i32::MAX)
        }
    };
    conn.execute(
        "UPDATE chapter
         SET content = ?1, content_plain = ?2, word_count = ?3, updated_at = datetime('now')
         WHERE id = ?4",
        params![content, server_plain, server_word_count, id],
    )?;
    Ok(())
}

/// 找出正文里提到过某个词的全部章节（按命中次数降序）。
///
/// 这是「改动早期设定后，哪些后续章节可能受影响」的**确定性**版本：
/// 只做字面匹配，不调模型。它的价值在于先把候选面收窄 ——
/// 有没有真的需要同步修改，交给作者或后续的模型判断。
///
/// 用 LIKE 先粗筛（能走不到索引，但章节量级下可接受），
/// 再在 Rust 侧数出现次数并截取上下文，避免在 SQL 里做子串计数。
pub fn find_chapters_mentioning(
    conn: &Connection,
    novel_id: &str,
    term: &str,
) -> Result<Vec<shared_types::AffectedChapter>> {
    let term = term.trim();
    if term.is_empty() {
        return Ok(Vec::new());
    }

    // 词条先转义 LIKE 通配符再拼接：`%` / `_` / `\` 必须按字面搜索，
    // 否则搜 `100%` 会命中 `1000`、搜 `a_b` 会命中 `axb`（与全书搜索共用
    // `db::search::escape_like`，理由见该函数）。
    let escaped = super::search::escape_like(term);
    let mut stmt = conn.prepare(
        "SELECT id, title, content_plain FROM chapter
         WHERE novel_id = ?1 AND deleted_at IS NULL
           AND content_plain LIKE '%' || ?2 || '%' ESCAPE '\\'
         ORDER BY sort_order ASC, created_at ASC",
    )?;

    let rows = stmt.query_map(params![novel_id, escaped], |row| {
        let id: String = row.get(0)?;
        let title: String = row.get(1)?;
        let plain: String = row.get(2)?;
        Ok((id, title, plain))
    })?;

    let mut out = Vec::new();
    for row in rows {
        let (id, title, plain) = row?;
        let hits = plain.matches(term).count() as i64;
        if hits == 0 {
            // LIKE 已经筛过，理论上不会走到这里；留个保护免得出现"命中 0 次"的脏结果
            continue;
        }
        out.push(shared_types::AffectedChapter {
            id,
            title,
            hits,
            snippet: snippet_around(&plain, term, 40),
        });
    }

    out.sort_by(|a, b| b.hits.cmp(&a.hits).then(a.title.cmp(&b.title)));
    Ok(out)
}

/// 截取首次命中位置前后的上下文，按字符切（中文不能被切碎）。
fn snippet_around(text: &str, term: &str, radius: usize) -> String {
    let Some(byte_pos) = text.find(term) else {
        return String::new();
    };
    snippet_around_at(text, byte_pos, term, radius)
}

/// 截取**指定字节位置**命中处的上下文。
///
/// 全书搜索要在同一章里返回多处片段，不能只取第一次命中，
/// 因此把「按位置切片」单独提出来供 `db::search` 复用 ——
/// 两处各写一份的话，中文边界处理迟早会分叉。
pub fn snippet_around_at(text: &str, byte_pos: usize, term: &str, radius: usize) -> String {
    let start_chars = text[..byte_pos].chars().count();
    let chars: Vec<char> = text.chars().collect();
    let from = start_chars.saturating_sub(radius);
    let to = (start_chars + term.chars().count() + radius).min(chars.len());
    let mut s: String = chars[from..to].iter().collect();
    if from > 0 {
        s.insert(0, '…');
    }
    if to < chars.len() {
        s.push('…');
    }
    s
}

pub fn update_chapter_meta(
    conn: &Connection,
    id: &str,
    title: &str,
    summary: &str,
    status: &str,
) -> Result<()> {
    crate::db::setting_tx::with_savepoint(conn, "sp_update_chapter_meta", || {
        let old_info: Option<(String, String)> = conn
            .query_row(
                "SELECT novel_id, summary FROM chapter WHERE id = ?1",
                params![id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .ok();

        conn.execute(
            "UPDATE chapter
             SET title = ?1, summary = ?2, status = ?3, updated_at = datetime('now')
             WHERE id = ?4",
            params![title, summary, status, id],
        )?;

        if let Some((novel_id, old_s)) = old_info {
            if old_s != summary {
                crate::db::setting_tx::record_setting_change(
                    conn,
                    &novel_id,
                    Some(id),
                    "chapter",
                    id,
                    title,
                    &old_s,
                    summary,
                    "用户手动编辑",
                )?;
            }
        }
        Ok(())
    })
}

/// 更新章节的视角角色与故事时间（任务书 T11）。
///
/// 与 `update_chapter_meta` 分开：摘要/状态随编辑随手变，
/// POV/story_time 是低频元数据，右栏一个独立入口维护，
/// 合并进 meta 会让前端每次都多传两个参数。
pub fn update_chapter_pov(
    conn: &Connection,
    id: &str,
    pov_character_id: Option<&str>,
    story_time: Option<&str>,
) -> Result<()> {
    conn.execute(
        "UPDATE chapter
         SET pov_character_id = ?1, story_time = ?2, updated_at = datetime('now')
         WHERE id = ?3",
        params![pov_character_id, story_time, id],
    )?;
    Ok(())
}

pub fn move_chapter_to_volume(    conn: &Connection,
    chapter_id: &str,
    new_volume_id: &str,
    new_sort_order: i32,
) -> Result<()> {
    conn.execute(
        "UPDATE chapter 
         SET volume_id = ?1, sort_order = ?2, updated_at = datetime('now') 
         WHERE id = ?3",
        params![new_volume_id, new_sort_order, chapter_id],
    )?;
    Ok(())
}

pub fn reorder_chapters(conn: &Connection, chapter_ids: &[String]) -> Result<()> {
    // 同 reorder_volumes：逐条 UPDATE 必须原子，失败时保持原顺序。
    crate::db::setting_tx::with_savepoint(conn, "sp_reorder_chapters", || {
        for (idx, id) in chapter_ids.iter().enumerate() {
            conn.execute(
                "UPDATE chapter SET sort_order = ?1 WHERE id = ?2",
                params![idx as i32, id],
            )?;
        }
        Ok(())
    })
}

pub fn delete_chapter(conn: &Connection, id: &str) -> Result<()> {
    conn.execute(
        "UPDATE chapter SET deleted_at = datetime('now') WHERE id = ?1",
        params![id],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_pool(tag: &str) -> crate::db::DbPool {
        // 走 init_db 的完整迁移阶梯：只跑 V001 时 chapter 的后加列
        // （如 pov_character_id）不存在，mapper 的查询会直接报错。
        let dir = std::env::temp_dir().join(format!(
            "ew_chapter_tests_{tag}_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let pool = crate::db::init_db(dir).expect("初始化测试库");
        let conn = pool.get().unwrap();
        // chapter 对 novel/volume 有外键：先建父行，后面的用例才插得进章节。
        conn.execute("INSERT INTO novel (id) VALUES ('n1')", []).unwrap();
        conn.execute(
            "INSERT INTO volume (id, novel_id) VALUES ('v1', 'n1')",
            [],
        )
        .unwrap();
        pool
    }

    fn create(conn: &Connection, title: &str) -> String {
        create_chapter(conn, "n1", "v1", title, "").unwrap().id
    }

    fn doc_with_paragraphs(paragraphs: &[&str]) -> String {
        let content: Vec<serde_json::Value> = paragraphs
            .iter()
            .map(|p| {
                serde_json::json!({
                    "type": "paragraph",
                    "content": [{ "type": "text", "text": p }]
                })
            })
            .collect();
        serde_json::json!({ "type": "doc", "content": content }).to_string()
    }

    #[test]
    fn save_recomputes_word_count_and_plain_from_tiptap_doc() {
        let pool = setup_pool("recompute");
        let conn = pool.get().unwrap();
        let id = create(&conn, "第一章");
        let doc = doc_with_paragraphs(&["青霜剑在此。"]);

        // 调用方传了完全错误的纯文本与字数 —— 服务端必须以 doc 为准重算，
        // 每日字数与全文搜索都建立在这两个值上，不能任由前端说了算。
        save_chapter_content(&conn, &id, &doc, "错误纯文本", 999).unwrap();

        let saved = get_chapter(&conn, &id).unwrap().expect("章节应存在");
        assert_eq!(saved.content_plain, "青霜剑在此。");
        assert_eq!(saved.word_count, 6);
    }

    #[test]
    fn save_counts_image_leaf_and_derives_plain_via_export() {
        let pool = setup_pool("image");
        let conn = pool.get().unwrap();
        let id = create(&conn, "看图章");
        let doc = r#"{"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":"看图"}]},{"type":"image","attrs":{"src":"asset://local/images/x.png","alt":"插图"}}]}"#;

        save_chapter_content(&conn, &id, doc, "看图", 2).unwrap();

        let saved = get_chapter(&conn, &id).unwrap().expect("章节应存在");
        // 字数：2 个文本字符 + 图片叶节点 1；纯文本走导出侧口径（图片取 alt）。
        assert_eq!(saved.word_count, 3);
        assert_eq!(saved.content_plain, "看图\n\n插图");
    }

    #[test]
    fn save_legacy_non_doc_falls_back_to_caller_plain() {
        let pool = setup_pool("legacy");
        let conn = pool.get().unwrap();
        let id = create(&conn, "历史章");

        // 历史 HTML / `{}` 占位只有内部与测试路径在用：保留调用方纯文本，
        // 字数改按该纯文本重算（仍不使用调用方给的字数 999）。
        save_chapter_content(&conn, &id, "{}", "沈砚走后，殿门合拢。", 999).unwrap();

        let saved = get_chapter(&conn, &id).unwrap().expect("章节应存在");
        assert_eq!(saved.content_plain, "沈砚走后，殿门合拢。");
        assert_eq!(saved.word_count, 10);
    }

    #[test]
    fn find_chapters_mentioning_treats_like_wildcards_literally() {
        let pool = setup_pool("like");
        let conn = pool.get().unwrap();
        let texts = [
            ("进度章", "进度 100% 已完成"),
            ("千进章", "进度 1000 已完成"),
            ("代号章", "代号 a_b 出现"),
            ("干扰章", "代号 axb 出现"),
        ];
        let mut ids = Vec::new();
        for (title, text) in texts {
            let id = create(&conn, title);
            save_chapter_content(&conn, &id, "{}", text, 0).unwrap();
            ids.push(id);
        }

        let by_percent = find_chapters_mentioning(&conn, "n1", "100%").unwrap();
        assert_eq!(
            by_percent.iter().map(|a| a.id.as_str()).collect::<Vec<_>>(),
            vec![ids[0].as_str()],
            "搜 `100%` 只能命中字面含百分号的章节，不能命中 `1000`"
        );

        let by_underscore = find_chapters_mentioning(&conn, "n1", "a_b").unwrap();
        assert_eq!(
            by_underscore.iter().map(|a| a.id.as_str()).collect::<Vec<_>>(),
            vec![ids[2].as_str()],
            "搜 `a_b` 只能命中字面含下划线的章节，不能命中 `axb`"
        );

        let only_percent = find_chapters_mentioning(&conn, "n1", "%").unwrap();
        assert_eq!(
            only_percent.iter().map(|a| a.id.as_str()).collect::<Vec<_>>(),
            vec![ids[0].as_str()],
            "只搜 `%` 时不得退化为「匹配全部章节」"
        );
    }
}
