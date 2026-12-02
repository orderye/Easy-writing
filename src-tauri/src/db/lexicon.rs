use rusqlite::{params, Connection, OptionalExtension, Result};
use shared_types::LexiconEntry;
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

/// 词库分类的稳定标识。分类名同时进入自动补全的权重表与数据库，
/// 因此只在这里定义，调用方不得再写裸字符串。
pub const CATEGORY_WORLDVIEW: &str = "worldview";
pub const CATEGORY_CHARACTER: &str = "character";
pub const CATEGORY_PLOT: &str = "plot";
pub const CATEGORY_CORPUS: &str = "corpus";
pub const CATEGORY_CUSTOM: &str = "custom";

/// 某个分类允许进入词库的最大字符数。
///
/// 这些上限是**业务规则**，不是各入口的随手参数：角色名/别名比世界观标题短，
/// 语料扫描只收 2–8 字的词组。以前命令层、同步层、导入层各写一套
/// （20 / 25 / 30 / 40），同一条设定从不同入口进入会得到不同结果。
pub fn term_char_limit(category: &str) -> usize {
    match category {
        CATEGORY_CHARACTER => 20,
        CATEGORY_PLOT => 25,
        CATEGORY_WORLDVIEW => 30,
        CATEGORY_CORPUS => 8,
        // 用户手动导入/自定义词条允许更长。
        _ => 40,
    }
}

/// 分类优先级：同一词被多个来源使用时的显示分类。
///
/// 角色名 > 剧情标题 > 世界观标题 > 自定义 > 语料。低优先级来源
/// 不会把高优先级词条改掉；删除高优先级来源后，sync 会把低优先级补回来。
fn category_priority(category: &str) -> u8 {
    match category {
        CATEGORY_CHARACTER => 4,
        CATEGORY_PLOT => 3,
        CATEGORY_WORLDVIEW => 2,
        CATEGORY_CUSTOM => 1,
        CATEGORY_CORPUS => 0,
        _ => 1,
    }
}

/// 唯一入池判定：至少 2 个字，且不超过该分类上限。
///
/// 所有入口（手动保存、AI 提炼、同步、语料扫描、批量导入）都必须调用它，
/// 否则「同一条设定从不同入口进来结果不同」的问题会复发。
pub fn is_indexable_term(category: &str, term: &str) -> bool {
    let len = term.trim().chars().count();
    (2..=term_char_limit(category)).contains(&len)
}

pub fn list_lexicon(conn: &Connection, novel_id: &str) -> Result<Vec<LexiconEntry>> {
    let mut stmt = conn.prepare(
        "SELECT id, novel_id, term, category, frequency, source_id, created_at, updated_at
         FROM novel_lexicon
         WHERE novel_id = ?1
         ORDER BY frequency DESC, length(term) DESC, term ASC",
    )?;
    let rows = stmt.query_map(params![novel_id], |row| {
        Ok(LexiconEntry {
            id: row.get(0)?,
            novel_id: row.get(1)?,
            term: row.get(2)?,
            category: row.get(3)?,
            frequency: row.get(4)?,
            source_id: row.get(5)?,
            created_at: row.get(6)?,
            updated_at: row.get(7)?,
        })
    })?;

    let mut result = Vec::new();
    for r in rows {
        result.push(r?);
    }
    Ok(result)
}

pub fn upsert_lexicon_term(
    conn: &Connection,
    novel_id: &str,
    term: &str,
    category: &str,
    source_id: Option<&str>,
) -> Result<LexiconEntry> {
    let trimmed = term.trim();
    if trimmed.is_empty() {
        return Err(rusqlite::Error::InvalidQuery);
    }

    // 用 OptionalExtension 区分「确实没有这一行」与「查询本身失败」。
    // 旧实现把任何 Err 都当成「不存在」去 INSERT，库被锁/磁盘只读时会
    // 退化成一条难以定位的 UNIQUE 冲突，而不是原始错误。
    let existing: Option<(String, i32, String, String, Option<String>)> = conn
        .query_row(
            "SELECT id, frequency, category, created_at, source_id
             FROM novel_lexicon WHERE novel_id = ?1 AND term = ?2",
            params![novel_id, trimmed],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        )
        .optional()?;

    match existing {
        Some((id, freq, existing_category, created_at, existing_source)) => {
            // 语料扫描可以补充新词，但**不得**把已分类的角色/设定/剧情词条
            // 降级成 corpus —— 否则自动补全的权重会从 90 掉到 50。
            //
            // 自定义词条（custom）与语料词条（corpus）是用户/扫描器自己的数据，
            // 不能被设定保存"接管"：否则删除角色时会把用户手工加的同名词条
            // 一并删掉，频率也归零。保留原分类与原 source_id。
            let existing_is_user_owned =
                matches!(existing_category.as_str(), CATEGORY_CUSTOM | CATEGORY_CORPUS);
            // 当多个设定共用同一个词时，按固定优先级决定展示分类，
            // 而不是「谁最后写入谁赢」。否则剧情标题可以把角色名降级。
            let should_replace = !existing_is_user_owned
                && category_priority(category) >= category_priority(&existing_category);
            let effective_category = if should_replace {
                category
            } else {
                existing_category.as_str()
            };
            let effective_source = if should_replace {
                source_id.map(|s| s.to_string()).or(existing_source)
            } else {
                existing_source.clone()
            };
            conn.execute(
                "UPDATE novel_lexicon
                 SET category = ?1, source_id = ?2, updated_at = datetime('now')
                 WHERE id = ?3",
                params![effective_category, effective_source, id],
            )?;
            Ok(LexiconEntry {
                id,
                novel_id: novel_id.to_string(),
                term: trimmed.to_string(),
                category: effective_category.to_string(),
                frequency: freq,
                source_id: effective_source,
                created_at,
                updated_at: chrono::Utc::now().to_rfc3339(),
            })
        }
        None => {
            let id = Uuid::new_v4().to_string();
            let now = chrono::Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO novel_lexicon (id, novel_id, term, category, frequency, source_id, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, 1, ?5, ?6, ?6)",
                params![id, novel_id, trimmed, category, source_id, now],
            )?;
            Ok(LexiconEntry {
                id,
                novel_id: novel_id.to_string(),
                term: trimmed.to_string(),
                category: category.to_string(),
                frequency: 1,
                source_id: source_id.map(|s| s.to_string()),
                created_at: now.clone(),
                updated_at: now,
            })
        }
    }
}

/// 删除某条设定写入的词条。
///
/// 词条按 `(novel_id, term)` 唯一，`source_id` 只保留「最后一次写入者」。
/// 因此删除设定后还要让上层重新同步其余设定，把仍被别的角色/条目使用的
/// 同名关键词补回来。调用方见 `db::settings::delete_*`。
pub fn remove_source_terms(
    conn: &Connection,
    source_id: &str,
) -> Result<Vec<(String, String, String, i32)>> {
    // 先记下这些词条，删除/重建后尽量恢复：
    // - 共享别名被别的设定重新收录时，保留累计 frequency；
    // - user-owned（custom / corpus）词条即使暂时没有设定引用，也不能丢。
    let rows: Vec<(String, String, String, i32)> = {
        let mut stmt = conn.prepare(
            "SELECT novel_id, term, category, frequency
             FROM novel_lexicon WHERE source_id = ?1",
        )?;
        let mapped = stmt.query_map(params![source_id], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })?;
        mapped.collect::<Result<Vec<_>>>()?
    };

    let _deleted = conn.execute(
        "DELETE FROM novel_lexicon WHERE source_id = ?1",
        params![source_id],
    )?;

    for (novel_id, term, category, frequency) in &rows {
        if matches!(category.as_str(), CATEGORY_CUSTOM | CATEGORY_CORPUS) {
            // 用户自己的词条：原样放回（source_id 置空，不再属于已删除的设定）。
            conn.execute(
                "INSERT INTO novel_lexicon
                    (id, novel_id, term, category, frequency, source_id, created_at, updated_at)
                 SELECT ?1, ?2, ?3, ?4, ?5, NULL, datetime('now'), datetime('now')
                 WHERE NOT EXISTS (
                    SELECT 1 FROM novel_lexicon WHERE novel_id = ?2 AND term = ?3
                 )",
                params![
                    Uuid::new_v4().to_string(),
                    novel_id,
                    term,
                    category,
                    frequency
                ],
            )?;
        } else {
            // 设定词条：如果另一个设定仍在使用，sync 会重新插入；这里只补频率。
            conn.execute(
                "UPDATE novel_lexicon SET frequency = MAX(frequency, ?1)
                 WHERE novel_id = ?2 AND term = ?3",
                params![frequency, novel_id, term],
            )?;
        }
    }

    Ok(rows)
}

/// 重新索引一条设定的词条：先删掉它不再拥有的旧词，再写入当前词。
///
/// 只更新不删除会让重命名/删别名后旧词永远留在自动补全里。
/// 删除旧词后要重新同步其余设定，避免把「仍被别的角色当别名」的词误删。
pub fn reindex_setting_terms(
    conn: &Connection,
    novel_id: &str,
    category: &str,
    terms: &[&str],
    source_id: Option<&str>,
) {
    let Some(source_id) = source_id else {
        index_setting_terms(conn, novel_id, category, terms, None);
        return;
    };

    let keep: Vec<&str> = terms
        .iter()
        .copied()
        .map(str::trim)
        .filter(|t| is_indexable_term(category, t))
        .collect();

    let owned: Vec<String> = match conn
        .prepare("SELECT term FROM novel_lexicon WHERE source_id = ?1")
        .and_then(|mut stmt| {
            stmt.query_map(params![source_id], |row| row.get::<_, String>(0))?
                .collect::<Result<Vec<_>>>()
        }) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("[lexicon] 读取待清理词条失败（{source_id}）: {e}");
            return;
        }
    };

    let mut removed = false;
    for term in owned {
        if !keep.iter().any(|k| *k == term) {
            if let Err(e) = conn.execute(
                "DELETE FROM novel_lexicon WHERE source_id = ?1 AND term = ?2",
                params![source_id, term],
            ) {
                eprintln!("[lexicon] 清理旧词条失败（{term}）: {e}");
            } else {
                removed = true;
            }
        }
    }

    index_setting_terms(conn, novel_id, category, &keep, Some(source_id));

    if removed {
        if let Err(e) = sync_lexicon_from_settings(conn, novel_id) {
            eprintln!("[lexicon] 重建共享词条失败（{novel_id}）: {e}");
        }
    }
}

/// 把一条设定（及其别名）写入词库。best-effort：失败只留日志，不回滚设定。
///
/// 这是手动保存、AI 提炼、同人合并共用的唯一入口。以前命令层自己写了一遍，
/// AI 路径不经过命令层，于是 AI 创建的角色永远不会进入自动补全。
pub fn index_setting_terms(
    conn: &Connection,
    novel_id: &str,
    category: &str,
    terms: &[&str],
    source_id: Option<&str>,
) {
    for term in terms {
        if !is_indexable_term(category, term) {
            continue;
        }
        if let Err(e) = upsert_lexicon_term(conn, novel_id, term, category, source_id) {
            eprintln!("[lexicon] 索引设定词条失败（{term}）: {e}");
        }
    }
}

pub fn record_term_usage(conn: &Connection, novel_id: &str, term: &str) -> Result<()> {
    let trimmed = term.trim();
    conn.execute(
        "UPDATE novel_lexicon 
         SET frequency = frequency + 1, updated_at = datetime('now')
         WHERE novel_id = ?1 AND term = ?2",
        params![novel_id, trimmed],
    )?;
    Ok(())
}

pub fn delete_lexicon_term(conn: &Connection, id: &str) -> Result<()> {
    conn.execute("DELETE FROM novel_lexicon WHERE id = ?1", params![id])?;
    Ok(())
}

pub fn clear_lexicon_category(conn: &Connection, novel_id: &str, category: &str) -> Result<()> {
    conn.execute(
        "DELETE FROM novel_lexicon WHERE novel_id = ?1 AND category = ?2",
        params![novel_id, category],
    )?;
    Ok(())
}

/// Automatically synchronizes terms from Characters, Worldview entries, and Plot points
pub fn sync_lexicon_from_settings(conn: &Connection, novel_id: &str) -> Result<usize> {
    let mut added_count = 0;

    // 1. Sync from Worldview entries (功法、地名、宗派、世界观设定等)
    let mut stmt = conn.prepare(
        "SELECT id, title FROM worldview_entry WHERE novel_id = ?1 AND deleted_at IS NULL",
    )?;
    let rows = stmt.query_map(params![novel_id], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    for (id, title) in rows.flatten() {
        let t = title.trim();
        if is_indexable_term(CATEGORY_WORLDVIEW, t)
            && upsert_lexicon_term(conn, novel_id, t, CATEGORY_WORLDVIEW, Some(&id)).is_ok()
        {
            added_count += 1;
        }
    }

    // 2. Sync from Characters (角色姓名、别名/绰号)
    let mut stmt = conn.prepare(
        "SELECT id, name, aliases, profile FROM character WHERE novel_id = ?1 AND deleted_at IS NULL",
    )?;
    let rows = stmt.query_map(params![novel_id], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
        ))
    })?;
    for (id, name, aliases_json, profile_json) in rows.flatten() {
        let name_trim = name.trim();
        if is_indexable_term(CATEGORY_CHARACTER, name_trim)
            && upsert_lexicon_term(conn, novel_id, name_trim, CATEGORY_CHARACTER, Some(&id)).is_ok()
        {
            added_count += 1;
        }

        // 别名 JSON 的解析口径与上下文装配共用 `setting_view::parse_aliases`。
        for alias in crate::db::setting_view::parse_aliases(&aliases_json) {
            let a_trim = alias.trim();
            if is_indexable_term(CATEGORY_CHARACTER, a_trim)
                && upsert_lexicon_term(conn, novel_id, a_trim, CATEGORY_CHARACTER, Some(&id))
                    .is_ok()
            {
                added_count += 1;
            }
        }

        // Check profile for assets / kungfu / weapons
        if let Ok(profile_val) = serde_json::from_str::<serde_json::Value>(&profile_json) {
            if let Some(assets) = profile_val.get("assets").and_then(|v| v.as_array()) {
                for item in assets {
                    if let Some(n) = item.get("name").and_then(|v| v.as_str()) {
                        let item_name = n.trim();
                        if is_indexable_term(CATEGORY_CHARACTER, item_name)
                            && upsert_lexicon_term(
                                conn,
                                novel_id,
                                item_name,
                                CATEGORY_CHARACTER,
                                Some(&id),
                            )
                            .is_ok()
                        {
                            added_count += 1;
                        }
                    }
                }
            }
        }
    }

    // 3. Sync from Plot Items
    let mut stmt = conn.prepare(
        "SELECT id, title FROM plot_item WHERE novel_id = ?1 AND deleted_at IS NULL",
    )?;
    let rows = stmt.query_map(params![novel_id], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    for (id, title) in rows.flatten() {
        let t = title.trim();
        if is_indexable_term(CATEGORY_PLOT, t)
            && upsert_lexicon_term(conn, novel_id, t, CATEGORY_PLOT, Some(&id)).is_ok()
        {
            added_count += 1;
        }
    }

    Ok(added_count)
}

/// Scans chapter text and extracts frequent novel terms (2~8 Chinese characters)
pub fn scan_and_extract_corpus_terms(conn: &Connection, novel_id: &str) -> Result<usize> {
    let mut stmt = conn.prepare(
        "SELECT content_plain FROM chapter WHERE novel_id = ?1 AND deleted_at IS NULL",
    )?;
    let rows = stmt.query_map(params![novel_id], |row| row.get::<_, String>(0))?;

    // Collect all text
    let mut all_text = String::new();
    for text in rows.flatten() {
        all_text.push_str(&text);
        all_text.push('\n');
    }

    if all_text.is_empty() {
        return Ok(0);
    }

    // Common Chinese stopwords/connectives that should NOT be in lexicon
    let stop_words: HashSet<&'static str> = [
        "这个", "那个", "什么", "怎么", "如何", "为什么", "虽然", "但是", "因为", "所以",
        "如果", "不过", "而且", "然后", "就是", "还是", "没有", "不是", "可以", "可能",
        "已经", "现在", "这个时候", "突然之间", "与此同时", "不知不觉", "一时之间",
        "微微一笑", "摇了摇头", "点了点头", "深吸一口气", "倒吸一口凉气", "只见那",
        "自己", "他们", "我们", "你们", "大家", "所有人", "这一切", "无论如何",
    ].into_iter().collect();

    // Extract Chinese phrases between 2 and 6 characters
    // Clean text by punctuation
    let mut freq_map: HashMap<String, i32> = HashMap::new();
    
    // Split text into chunks by punctuation / whitespace
    let delimiters = [' ', '\t', '\n', '\r', '，', '。', '！', '？', '：', '；', '“', '”', '‘', '’', '（', '）', '《', '》', '【', '】', '…', '—', '、'];
    let chunks: Vec<&str> = all_text.split(|c| delimiters.contains(&c)).collect();

    for chunk in chunks {
        let chars: Vec<char> = chunk.chars().filter(|c| !c.is_ascii_whitespace()).collect();
        let len = chars.len();
        if len < 2 {
            continue;
        }

        // Check lengths 3, 4, 5, 6
        for n in [4, 3, 5, 2] {
            if len >= n {
                for window in chars.windows(n) {
                    let s: String = window.iter().collect();
                    // Must be all Chinese
                    if s.chars().all(|c| ('\u{4e00}'..='\u{9fff}').contains(&c))
                        && !stop_words.contains(s.as_str())
                    {
                        *freq_map.entry(s).or_insert(0) += 1;
                    }
                }
            }
        }
    }

    // Filter phrases that appear at least 3 times (or 4 times for 2-char)
    let mut extracted = 0;
    for (phrase, count) in freq_map {
        let char_count = phrase.chars().count();
        let min_count = if char_count == 2 { 4 } else { 3 };
        if count < min_count || !is_indexable_term(CATEGORY_CORPUS, &phrase) {
            continue;
        }

        // 只补新词，不覆盖既有分类。
        //
        // 旧实现先 `upsert(category="corpus")` 再按 category='corpus' 更新频率，
        // 于是「沈砚」这种已经由角色写入的词条会被降级成语料词，自动补全权重
        // 从 character(90) 掉到 corpus(50)。这里用带 WHERE 的 upsert：
        // 已存在的非 corpus 词条不会被改动，也不会被计入新增数。
        let id = Uuid::new_v4().to_string();
        let now = chrono::Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO novel_lexicon (id, novel_id, term, category, frequency, source_id, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, NULL, ?6, ?6)
             ON CONFLICT(novel_id, term) DO UPDATE SET
                frequency = excluded.frequency,
                updated_at = datetime('now')
             WHERE novel_lexicon.category = ?4",
            params![id, novel_id, phrase, CATEGORY_CORPUS, count, now],
        )?;
        // INSERT 或「更新了 corpus 词条」都算一条；被 WHERE 挡掉时为 0。
        extracted += conn.changes() as usize;
    }

    Ok(extracted)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_test_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS novel (
                id          TEXT PRIMARY KEY,
                title       TEXT NOT NULL DEFAULT '未命名作品',
                synopsis    TEXT NOT NULL DEFAULT '',
                created_at  TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at  TEXT NOT NULL DEFAULT (datetime('now')),
                deleted_at  TEXT
            );
            CREATE TABLE IF NOT EXISTS worldview_entry (
                id                  TEXT PRIMARY KEY,
                novel_id            TEXT NOT NULL,
                group_name          TEXT NOT NULL DEFAULT '',
                title               TEXT NOT NULL,
                content             TEXT NOT NULL DEFAULT '',
                origin              TEXT NOT NULL DEFAULT 'manual',
                source_chapter_id   TEXT,
                sort_order          INTEGER NOT NULL DEFAULT 0,
                created_at          TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at          TEXT NOT NULL DEFAULT (datetime('now')),
                deleted_at          TEXT
            );
            CREATE TABLE IF NOT EXISTS character (
                id                  TEXT PRIMARY KEY,
                novel_id            TEXT NOT NULL,
                name                TEXT NOT NULL,
                aliases             TEXT NOT NULL DEFAULT '[]',
                profile             TEXT NOT NULL DEFAULT '{}',
                origin              TEXT NOT NULL DEFAULT 'manual',
                source_chapter_id   TEXT,
                sort_order          INTEGER NOT NULL DEFAULT 0,
                created_at          TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at          TEXT NOT NULL DEFAULT (datetime('now')),
                deleted_at          TEXT
            );
            CREATE TABLE IF NOT EXISTS plot_item (
                id                  TEXT PRIMARY KEY,
                novel_id            TEXT NOT NULL,
                title               TEXT NOT NULL,
                content             TEXT NOT NULL DEFAULT '',
                kind                TEXT NOT NULL DEFAULT 'mainline',
                status              TEXT NOT NULL DEFAULT 'planted',
                chapter_id          TEXT,
                resolved_chapter_id TEXT,
                origin              TEXT NOT NULL DEFAULT 'manual',
                sort_order          INTEGER NOT NULL DEFAULT 0,
                created_at          TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at          TEXT NOT NULL DEFAULT (datetime('now')),
                deleted_at          TEXT
            );
            CREATE TABLE IF NOT EXISTS chapter (
                id                  TEXT PRIMARY KEY,
                novel_id            TEXT NOT NULL,
                volume_id           TEXT NOT NULL DEFAULT '',
                title               TEXT NOT NULL DEFAULT '',
                summary             TEXT NOT NULL DEFAULT '',
                content             TEXT NOT NULL DEFAULT '{}',
                content_plain       TEXT NOT NULL DEFAULT '',
                word_count          INTEGER NOT NULL DEFAULT 0,
                status              TEXT NOT NULL DEFAULT 'draft',
                extracted_hash      TEXT,
                sort_order          INTEGER NOT NULL DEFAULT 0,
                created_at          TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at          TEXT NOT NULL DEFAULT (datetime('now')),
                deleted_at          TEXT
            );
            CREATE TABLE IF NOT EXISTS novel_lexicon (
                id          TEXT PRIMARY KEY,
                novel_id    TEXT NOT NULL,
                term        TEXT NOT NULL,
                category    TEXT NOT NULL DEFAULT 'custom',
                frequency   INTEGER NOT NULL DEFAULT 1,
                source_id   TEXT,
                created_at  TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at  TEXT NOT NULL DEFAULT (datetime('now'))
            );
            CREATE UNIQUE INDEX IF NOT EXISTS idx_lexicon_novel_term ON novel_lexicon(novel_id, term);"
        ).unwrap();
        conn
    }

    #[test]
    fn test_lexicon_sync_and_ranking() {
        let conn = setup_test_db();
        let novel_id = "test-novel-1";

        // Insert Worldview: 降龙十八掌
        conn.execute(
            "INSERT INTO worldview_entry (id, novel_id, title) VALUES ('wv1', ?1, '降龙十八掌')",
            params![novel_id],
        ).unwrap();

        // Insert Character: 萧峰, 别名 乔帮主
        conn.execute(
            "INSERT INTO character (id, novel_id, name, aliases) VALUES ('ch1', ?1, '萧峰', '[\"乔帮主\"]')",
            params![novel_id],
        ).unwrap();

        let count = sync_lexicon_from_settings(&conn, novel_id).unwrap();
        assert!(count >= 3);

        let list = list_lexicon(&conn, novel_id).unwrap();
        let terms: Vec<String> = list.iter().map(|e| e.term.clone()).collect();
        assert!(terms.contains(&"降龙十八掌".to_string()));
        assert!(terms.contains(&"萧峰".to_string()));
        assert!(terms.contains(&"乔帮主".to_string()));

        // Increase frequency
        record_term_usage(&conn, novel_id, "降龙十八掌").unwrap();
        let updated_list = list_lexicon(&conn, novel_id).unwrap();
        assert_eq!(updated_list[0].term, "降龙十八掌");
        assert_eq!(updated_list[0].frequency, 2);
    }
}

