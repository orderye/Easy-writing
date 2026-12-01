//! 多语句写入的原子性与软删除恢复边界。
//!
//! 这些用例专门验证「中途失败」和「早先独立删除」两种真实场景：
//! 旧实现逐条自动提交，失败会留下半套排序/级联；恢复则会把用户
//! 早先删掉的内容一起复活。

mod common;

use easy_writing_lib::db;
use rusqlite::params;

fn setup() -> (db::DbPool, String, String, Vec<String>) {
    let dir = common::temp_dir("transaction_atomicity");
    let pool = db::init_db(dir).unwrap();
    let conn = pool.get().unwrap();
    let novel = db::novel::create_novel(&conn, "原子性", "").unwrap();
    let vol = db::volume::create_volume(&conn, &novel.id, "第一卷", "").unwrap();
    let c1 = db::chapter::create_chapter(&conn, &novel.id, &vol.id, "第一章", "").unwrap();
    let c2 = db::chapter::create_chapter(&conn, &novel.id, &vol.id, "第二章", "").unwrap();
    let c3 = db::chapter::create_chapter(&conn, &novel.id, &vol.id, "第三章", "").unwrap();
    (pool, novel.id, vol.id, vec![c1.id, c2.id, c3.id])
}

fn sort_order(conn: &rusqlite::Connection, table: &str, id: &str) -> i32 {
    conn.query_row(
        &format!("SELECT sort_order FROM {table} WHERE id = ?1"),
        params![id],
        |row| row.get(0),
    )
    .unwrap()
}

fn deleted(conn: &rusqlite::Connection, table: &str, id: &str) -> bool {
    conn.query_row(
        &format!("SELECT deleted_at IS NOT NULL FROM {table} WHERE id = ?1"),
        params![id],
        |row| row.get(0),
    )
    .unwrap()
}

#[test]
fn reorder_chapters_rolls_back_on_mid_loop_failure() {
    let (pool, _novel, _vol, chapters) = setup();
    let conn = pool.get().unwrap();
    // 初始顺序 0,1,2。目标顺序把第三章提到最前，并在第二章上强制失败。
    // 目标顺序 [C,B,A] 会把 B 的 sort_order 设为 1；在该行上强制失败。
    conn.execute_batch(
        "CREATE TEMP TRIGGER fail_chapter_reorder BEFORE UPDATE ON chapter
         WHEN NEW.sort_order = 1 BEGIN SELECT RAISE(ABORT, 'boom'); END;",
    )
    .unwrap();

    let order = vec![
        chapters[2].clone(),
        chapters[1].clone(),
        chapters[0].clone(),
    ];
    assert!(db::chapter::reorder_chapters(&conn, &order).is_err());

    // 没有事务时，第三章已经变成 0；有事务则必须仍是 2。
    assert_eq!(sort_order(&conn, "chapter", &chapters[2]), 2);
    assert_eq!(sort_order(&conn, "chapter", &chapters[1]), 1);
    assert_eq!(sort_order(&conn, "chapter", &chapters[0]), 0);
}

#[test]
fn delete_volume_rolls_back_when_cascade_fails() {
    let (pool, _novel, vol, _chapters) = setup();
    let conn = pool.get().unwrap();
    conn.execute_batch(
        "CREATE TEMP TRIGGER fail_chapter_soft_delete BEFORE UPDATE ON chapter
         WHEN NEW.deleted_at IS NOT NULL BEGIN SELECT RAISE(ABORT, 'boom'); END;",
    )
    .unwrap();

    assert!(db::volume::delete_volume(&conn, &vol).is_err());
    assert!(!deleted(&conn, "volume", &vol), "卷的软删除必须随章节失败回滚");
}

#[test]
fn restoring_a_volume_does_not_resurrect_chapters_deleted_earlier() {
    let (pool, _novel, vol, chapters) = setup();
    let conn = pool.get().unwrap();

    // 第二章早先被单独删除（模拟用户更早的操作）。
    db::chapter::delete_chapter(&conn, &chapters[1]).unwrap();
    conn.execute(
        "UPDATE chapter SET deleted_at = '2020-01-01 00:00:00' WHERE id = ?1",
        params![chapters[1]],
    )
    .unwrap();

    // 再删除整卷：只级联仍在的章节。
    db::volume::delete_volume(&conn, &vol).unwrap();
    assert!(deleted(&conn, "chapter", &chapters[1]));

    db::trash::restore_trash_item(&conn, "volume", &vol).unwrap();

    assert!(!deleted(&conn, "volume", &vol));
    assert!(!deleted(&conn, "chapter", &chapters[0]), "同批删除的章节应恢复");
    assert!(deleted(&conn, "chapter", &chapters[1]), "早先删除的章节不应被复活");
}

#[test]
fn restoring_a_chapter_does_not_resurrect_a_separately_deleted_volume() {
    let (pool, _novel, vol, chapters) = setup();
    let conn = pool.get().unwrap();

    db::chapter::delete_chapter(&conn, &chapters[0]).unwrap();
    conn.execute(
        "UPDATE chapter SET deleted_at = '2020-01-01 00:00:00' WHERE id = ?1",
        params![chapters[0]],
    )
    .unwrap();
    // 之后整卷被删除（这次不会覆盖已删章节的时间戳）。
    db::volume::delete_volume(&conn, &vol).unwrap();

    // 卷删除得更晚：恢复章会把「不再属于任何卷」的章塞回一个仍隐藏的卷，
    // 列表与回收站都看不到。必须明确报错，而不是假成功。
    assert!(db::trash::restore_trash_item(&conn, "chapter", &chapters[0]).is_err());
    assert!(deleted(&conn, "chapter", &chapters[0]));
    assert!(deleted(&conn, "volume", &vol));
}

#[test]
fn restoring_a_novel_does_not_resurrect_chapters_deleted_earlier() {
    let (pool, novel, _vol, chapters) = setup();
    let conn = pool.get().unwrap();

    db::chapter::delete_chapter(&conn, &chapters[2]).unwrap();
    conn.execute(
        "UPDATE chapter SET deleted_at = '2020-01-01 00:00:00' WHERE id = ?1",
        params![chapters[2]],
    )
    .unwrap();
    db::novel::delete_novel(&conn, &novel).unwrap();

    db::trash::restore_trash_item(&conn, "novel", &novel).unwrap();

    assert!(!deleted(&conn, "novel", &novel));
    assert!(!deleted(&conn, "chapter", &chapters[0]));
    assert!(deleted(&conn, "chapter", &chapters[2]));
}

#[test]
fn cascade_uses_one_timestamp_across_parent_and_children() {
    // 跨秒会导致恢复时「同一次删除」判定失败。三条 UPDATE 必须共用一个时间戳。
    let (pool, novel, vol, chapters) = setup();
    let conn = pool.get().unwrap();
    db::novel::delete_novel(&conn, &novel).unwrap();

    let novel_ts: String = conn
        .query_row("SELECT deleted_at FROM novel WHERE id = ?1", params![novel], |r| r.get(0))
        .unwrap();
    let vol_ts: String = conn
        .query_row("SELECT deleted_at FROM volume WHERE id = ?1", params![vol], |r| r.get(0))
        .unwrap();
    let ch_ts: String = conn
        .query_row(
            "SELECT deleted_at FROM chapter WHERE id = ?1",
            params![chapters[0]],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(novel_ts, vol_ts);
    assert_eq!(novel_ts, ch_ts);
}

#[test]
fn volume_cascade_uses_one_timestamp() {
    let (pool, _novel, vol, chapters) = setup();
    let conn = pool.get().unwrap();
    db::volume::delete_volume(&conn, &vol).unwrap();

    let vol_ts: String = conn
        .query_row("SELECT deleted_at FROM volume WHERE id = ?1", params![vol], |r| r.get(0))
        .unwrap();
    let ch_ts: String = conn
        .query_row(
            "SELECT deleted_at FROM chapter WHERE id = ?1",
            params![chapters[0]],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(vol_ts, ch_ts);
}

#[test]
fn unknown_trash_type_is_an_error_not_silent_success() {
    let (pool, _novel, _vol, _chapters) = setup();
    let conn = pool.get().unwrap();
    assert!(db::trash::restore_trash_item(&conn, "nonsense", "x").is_err());
}
