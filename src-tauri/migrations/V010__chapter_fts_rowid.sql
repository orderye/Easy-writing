-- PR-14（性能）：把 chapter_fts 的删除/更新从「按 UNINDEXED chapter_id 全表扫描」
-- 改为「按稳定 rowid O(1)」。
--
-- 为什么不直接把 FTS 的 rowid 设成 chapter.rowid：
--   chapter 没有 INTEGER PRIMARY KEY，VACUUM 后 rowid 可能变化；
--   一旦变化，FTS 行就指错章节。这里用独立的 AUTOINCREMENT 映射表，
--   FTS 行只认 chapter_fts_map.fts_rowid，和 chapter.rowid 解耦。
--
-- 保留 chapter_id / novel_id / title / content_plain 列不变：
--   查询、片段生成和现有测试都不需要改；本次只解决删除路径的复杂度。

DROP TRIGGER IF EXISTS chapter_fts_ai;
DROP TRIGGER IF EXISTS chapter_fts_au;
DROP TRIGGER IF EXISTS chapter_fts_ad;

-- 重建索引与映射，确保存量一致（派生数据，可从 chapter 完整恢复）。
DELETE FROM chapter_fts;

CREATE TABLE IF NOT EXISTS chapter_fts_map (
    fts_rowid INTEGER PRIMARY KEY AUTOINCREMENT,
    chapter_id TEXT NOT NULL UNIQUE
);

INSERT OR IGNORE INTO chapter_fts_map (chapter_id)
SELECT id FROM chapter WHERE deleted_at IS NULL;

INSERT INTO chapter_fts (rowid, chapter_id, novel_id, title, content_plain)
SELECT m.fts_rowid, c.id, c.novel_id, c.title, c.content_plain
FROM chapter_fts_map m
JOIN chapter c ON c.id = m.chapter_id
WHERE c.deleted_at IS NULL;

CREATE TRIGGER chapter_fts_ai AFTER INSERT ON chapter
WHEN new.deleted_at IS NULL
BEGIN
    INSERT OR IGNORE INTO chapter_fts_map (chapter_id) VALUES (new.id);
    INSERT INTO chapter_fts (rowid, chapter_id, novel_id, title, content_plain)
    SELECT m.fts_rowid, new.id, new.novel_id, new.title, new.content_plain
    FROM chapter_fts_map m
    WHERE m.chapter_id = new.id;
END;

CREATE TRIGGER chapter_fts_au AFTER UPDATE ON chapter
WHEN old.title IS NOT new.title
  OR old.content_plain IS NOT new.content_plain
  OR old.deleted_at IS NOT new.deleted_at
BEGIN
    INSERT OR IGNORE INTO chapter_fts_map (chapter_id) VALUES (new.id);
    -- 按 rowid 删除：旧实现的 WHERE chapter_id = ... 会扫整张 FTS 索引。
    DELETE FROM chapter_fts
    WHERE rowid = (SELECT fts_rowid FROM chapter_fts_map WHERE chapter_id = old.id);
    INSERT INTO chapter_fts (rowid, chapter_id, novel_id, title, content_plain)
    SELECT m.fts_rowid, new.id, new.novel_id, new.title, new.content_plain
    FROM chapter_fts_map m
    WHERE m.chapter_id = new.id AND new.deleted_at IS NULL;
END;

CREATE TRIGGER chapter_fts_ad AFTER DELETE ON chapter
BEGIN
    DELETE FROM chapter_fts
    WHERE rowid = (SELECT fts_rowid FROM chapter_fts_map WHERE chapter_id = old.id);
    DELETE FROM chapter_fts_map WHERE chapter_id = old.id;
END;
