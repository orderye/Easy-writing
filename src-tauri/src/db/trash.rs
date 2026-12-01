use rusqlite::{params, Connection, OptionalExtension, Result};
use shared_types::TrashItem;

/// 列出**已删除的作品**。
///
/// 与 `list_trash_items` 的「以当前作品为作用域」不同：被删除的 novel 不属于
/// 任何现存作品，无法从作品维度查到，因此必须单独提供一个跨作品作用域的入口，
/// 否则「删除作品」就等同于永久丢失。
pub fn list_deleted_novels(conn: &Connection) -> Result<Vec<TrashItem>> {
    let mut stmt = conn.prepare(
        "SELECT id, id AS novel_id, 'novel' AS item_type, title,
                substr(synopsis, 1, 100) AS snippet, deleted_at
         FROM novel
         WHERE deleted_at IS NOT NULL
         ORDER BY deleted_at DESC",
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(TrashItem {
            id: row.get(0)?,
            novel_id: row.get(1)?,
            item_type: row.get(2)?,
            title: row.get(3)?,
            snippet: row.get(4)?,
            deleted_at: row.get(5)?,
        })
    })?;

    let mut list = Vec::new();
    for r in rows {
        list.push(r?);
    }
    Ok(list)
}

/// 软删除一个作品，并级联软删除其下全部卷与章节。
///
/// 级联是必要的：`list_volumes` / `list_chapter_headers` 只按 novel_id 过滤，
/// 若只标记 novel，恢复后各卷章的 deleted_at 仍是旧值，会出现「作品回来了但里面空了」
/// 或「卷还留在别的作品的回收站里」这类不一致。
pub fn soft_delete_novel(conn: &Connection, novel_id: &str) -> Result<()> {
    // 作品/卷/章三条软删除必须原子：否则恢复时会看到「作品回来了但里面空了」。
    //
    // 三条语句共用同一个时间戳。旧实现各写一次 datetime('now')，大作品在
    // 跨秒时卷/章时间戳会差 1 秒，恢复的「同一时刻删除」判定就对不上。
    crate::db::setting_tx::with_savepoint(conn, "sp_soft_delete_novel", || {
        let ts: String = conn.query_row("SELECT datetime('now')", [], |row| row.get(0))?;
        conn.execute(
            "UPDATE novel SET deleted_at = ?2 WHERE id = ?1 AND deleted_at IS NULL",
            params![novel_id, &ts],
        )?;
        conn.execute(
            "UPDATE volume SET deleted_at = ?2
             WHERE novel_id = ?1 AND deleted_at IS NULL",
            params![novel_id, &ts],
        )?;
        conn.execute(
            "UPDATE chapter SET deleted_at = ?2
             WHERE novel_id = ?1 AND deleted_at IS NULL",
            params![novel_id, &ts],
        )?;
        Ok(())
    })
}

/// 恢复一个作品，并把它级联软删除的卷/章一并恢复。
///
/// 只恢复「因这次作品删除而被连带标记」的卷章：用 `soft_delete_novel` 的
/// 同一时间戳条件无法精确区分，因此这里恢复全部同属该作品的卷章——
/// 这与 volume/chapter 的恢复语义一致（恢复卷会连带恢复其章节）。
pub fn restore_novel(conn: &Connection, novel_id: &str) -> Result<()> {
    crate::db::setting_tx::with_savepoint(conn, "sp_restore_novel", || {
        // 只恢复「因这次删除小说而被连带标记」的卷章：
        // 删除时级联写入同一个 datetime('now')，此前已单独删除的卷章时间戳更早，
        // 不应被这次恢复顺手复活。旧实现无条件恢复全部，会把用户早先删掉的内容带回来。
        conn.execute(
            "UPDATE chapter SET deleted_at = NULL, updated_at = datetime('now')
             WHERE novel_id = ?1
               AND deleted_at >= (SELECT deleted_at FROM novel WHERE id = ?1)",
            params![novel_id],
        )?;
        conn.execute(
            "UPDATE volume SET deleted_at = NULL, updated_at = datetime('now')
             WHERE novel_id = ?1
               AND deleted_at >= (SELECT deleted_at FROM novel WHERE id = ?1)",
            params![novel_id],
        )?;
        conn.execute(
            "UPDATE novel SET deleted_at = NULL, updated_at = datetime('now') WHERE id = ?1",
            params![novel_id],
        )?;
        Ok(())
    })
}

/// 彻底删除一个作品（连同其全部内容）。外键均为 ON DELETE CASCADE，
/// 故删除 novel 行会连带清理卷/章/设定/对话等所有从属数据。
pub fn purge_novel(conn: &Connection, novel_id: &str) -> Result<()> {
    conn.execute("DELETE FROM novel WHERE id = ?1", params![novel_id])?;
    Ok(())
}

pub fn list_trash_items(conn: &Connection, novel_id: &str) -> Result<Vec<TrashItem>> {
    let mut stmt = conn.prepare(
        "SELECT id, novel_id, 'volume' as item_type, title, summary as snippet, deleted_at 
         FROM volume 
         WHERE novel_id = ?1 AND deleted_at IS NOT NULL
         UNION ALL
         SELECT id, novel_id, 'chapter' as item_type, title, substr(content_plain, 1, 100) as snippet, deleted_at 
         FROM chapter 
         WHERE novel_id = ?1 AND deleted_at IS NOT NULL
         UNION ALL
         SELECT id, novel_id, 'worldview' as item_type, title, substr(content, 1, 100) as snippet, deleted_at 
         FROM worldview_entry 
         WHERE novel_id = ?1 AND deleted_at IS NOT NULL
         UNION ALL
         SELECT id, novel_id, 'character' as item_type, name as title, substr(profile, 1, 100) as snippet, deleted_at 
         FROM character 
         WHERE novel_id = ?1 AND deleted_at IS NOT NULL
         UNION ALL
         SELECT id, novel_id, 'plot' as item_type, title, substr(content, 1, 100) as snippet, deleted_at 
         FROM plot_item 
         WHERE novel_id = ?1 AND deleted_at IS NOT NULL
         ORDER BY deleted_at DESC",
    )?;

    let rows = stmt.query_map(params![novel_id], |row| {
        Ok(TrashItem {
            id: row.get(0)?,
            novel_id: row.get(1)?,
            item_type: row.get(2)?,
            title: row.get(3)?,
            snippet: row.get(4)?,
            deleted_at: row.get(5)?,
        })
    })?;

    let mut list = Vec::new();
    for r in rows {
        list.push(r?);
    }
    Ok(list)
}

/// 确认条目确实在回收站里；未知/已恢复的 id 不能再返回成功。
fn ensure_trashed(conn: &Connection, table: &str, id: &str) -> Result<()> {
    let n: i32 = conn.query_row(
        &format!("SELECT COUNT(*) FROM {table} WHERE id = ?1 AND deleted_at IS NOT NULL"),
        params![id],
        |row| row.get(0),
    )?;
    if n == 0 {
        return Err(rusqlite::Error::InvalidParameterName(format!(
            "回收站条目不存在或已恢复：{id}"
        )));
    }
    Ok(())
}

pub fn restore_trash_item(conn: &Connection, item_type: &str, item_id: &str) -> Result<()> {
    // 恢复一个条目经常要连带恢复父子记录，必须原子；未知类型不再静默成功，
    // 否则前端传错 item_type 会得到「恢复成功」但什么都没发生。
    crate::db::setting_tx::with_savepoint(conn, "sp_restore_trash_item", || {
        match item_type {
            "novel" => {
                ensure_trashed(conn, "novel", item_id)?;
                restore_novel(conn, item_id)?;
            }
            "volume" => {
                ensure_trashed(conn, "volume", item_id)?;
                // 先按「卷被删除的同一时刻」恢复章节，再恢复卷本身；
                // 早先单独删除的章节时间戳更早，不应被这次恢复顺手复活。
                conn.execute(
                    "UPDATE chapter SET deleted_at = NULL, updated_at = datetime('now')
                     WHERE volume_id = ?1
                       AND deleted_at >= (SELECT deleted_at FROM volume WHERE id = ?1)",
                    params![item_id],
                )?;
                conn.execute(
                    "UPDATE volume SET deleted_at = NULL, updated_at = datetime('now') WHERE id = ?1",
                    params![item_id],
                )?;
            }
            "chapter" => {
                // 先看卷与章是不是同一次删除。
                // 若不是：仅恢复章会让它落在一个仍在回收站的卷里 —— 列表里
                // 看不到、回收站里也没有，等于「恢复成功但内容消失」。
                let state: Option<(Option<String>, Option<String>)> = conn
                    .query_row(
                        "SELECT c.deleted_at, v.deleted_at
                         FROM chapter c JOIN volume v ON v.id = c.volume_id
                         WHERE c.id = ?1",
                        params![item_id],
                        |row| Ok((row.get(0)?, row.get(1)?)),
                    )
                    .optional()?;
                let Some((chapter_deleted, volume_deleted)) = state else {
                    return Err(rusqlite::Error::InvalidParameterName(format!(
                        "回收站条目不存在：{item_id}"
                    )));
                };
                if chapter_deleted.is_none() {
                    return Err(rusqlite::Error::InvalidParameterName(format!(
                        "章节不在回收站：{item_id}"
                    )));
                }
                if let Some(volume_deleted) = volume_deleted {
                    let chapter_deleted = chapter_deleted.as_deref().unwrap_or("");
                    // 卷比章删得更晚：说明卷另有删除原因，不能借恢复章把它带回。
                    if volume_deleted.as_str() > chapter_deleted {
                        return Err(rusqlite::Error::InvalidParameterName(
                            "所在卷仍在回收站且删除晚于本章，请先恢复卷".to_string(),
                        ));
                    }
                    // 卷与章同批删除（或老数据跨秒导致卷略早）→ 一起恢复。
                    conn.execute(
                        "UPDATE volume SET deleted_at = NULL, updated_at = datetime('now')
                         WHERE id = (SELECT volume_id FROM chapter WHERE id = ?1)",
                        params![item_id],
                    )?;
                }
                let changed = conn.execute(
                    "UPDATE chapter SET deleted_at = NULL, updated_at = datetime('now') WHERE id = ?1",
                    params![item_id],
                )?;
                if changed == 0 {
                    return Err(rusqlite::Error::InvalidParameterName(format!(
                        "章节不在回收站：{item_id}"
                    )));
                }
            }
            "worldview" => {
                ensure_trashed(conn, "worldview_entry", item_id)?;
                conn.execute(
                    "UPDATE worldview_entry SET deleted_at = NULL, updated_at = datetime('now') WHERE id = ?1",
                    params![item_id],
                )?;
            }
            "character" => {
                ensure_trashed(conn, "character", item_id)?;
                conn.execute(
                    "UPDATE character SET deleted_at = NULL, updated_at = datetime('now') WHERE id = ?1",
                    params![item_id],
                )?;
            }
            "plot" => {
                ensure_trashed(conn, "plot_item", item_id)?;
                conn.execute(
                    "UPDATE plot_item SET deleted_at = NULL, updated_at = datetime('now') WHERE id = ?1",
                    params![item_id],
                )?;
            }
            other => {
                return Err(rusqlite::Error::InvalidParameterName(format!(
                    "未知回收站类型：{other}"
                )));
            }
        }
        Ok(())
    })
}

/// 彻底删除回收站中的一个项目。
///
/// **必须整组原子**：`"volume"` 分支要连删章节与卷两条语句。
/// 旧实现直接顺序执行两条 DELETE，中途出错会留下「章节没了、卷还在」的
/// 半删除状态，而且没有任何回滚手段。这里包进事务，由调用方传入 `&mut` 连接。
pub fn purge_trash_item(
    conn: &mut Connection,
    item_type: &str,
    item_id: &str,
) -> Result<()> {
    let tx = conn.transaction()?;

    match item_type {
        "novel" => {
            purge_novel(&tx, item_id)?;
        }
        "volume" => {
            tx.execute("DELETE FROM chapter WHERE volume_id = ?1", params![item_id])?;
            tx.execute("DELETE FROM volume WHERE id = ?1", params![item_id])?;
        }
        "chapter" => {
            tx.execute("DELETE FROM chapter WHERE id = ?1", params![item_id])?;
        }
        "worldview" => {
            tx.execute("DELETE FROM worldview_entry WHERE id = ?1", params![item_id])?;
        }
        "character" => {
            tx.execute("DELETE FROM character WHERE id = ?1", params![item_id])?;
        }
        "plot" => {
            tx.execute("DELETE FROM plot_item WHERE id = ?1", params![item_id])?;
        }
        _ => {}
    }
    tx.commit()?;
    Ok(())
}

/// 清空某作品的整个回收站（5 张表的软删记录）。
///
/// 同上：5 条 DELETE 必须同生共死，否则磁盘满 / 库被锁时
/// 会留下「章节清空了但设定还在」的残局。
pub fn empty_trash(conn: &mut Connection, novel_id: &str) -> Result<()> {
    let tx = conn.transaction()?;

    tx.execute(
        "DELETE FROM chapter WHERE novel_id = ?1 AND deleted_at IS NOT NULL",
        params![novel_id],
    )?;
    tx.execute(
        "DELETE FROM volume WHERE novel_id = ?1 AND deleted_at IS NOT NULL",
        params![novel_id],
    )?;
    tx.execute(
        "DELETE FROM worldview_entry WHERE novel_id = ?1 AND deleted_at IS NOT NULL",
        params![novel_id],
    )?;
    tx.execute(
        "DELETE FROM character WHERE novel_id = ?1 AND deleted_at IS NOT NULL",
        params![novel_id],
    )?;
    tx.execute(
        "DELETE FROM plot_item WHERE novel_id = ?1 AND deleted_at IS NOT NULL",
        params![novel_id],
    )?;
    tx.commit()?;
    Ok(())
}
