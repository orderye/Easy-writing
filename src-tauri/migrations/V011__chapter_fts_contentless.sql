-- PR-15（存储）：chapter_fts 改为 contentless，只保留 trigram 索引。
--
-- V010 已经用 chapter_fts_map 把删除/更新变成按 rowid O(1)，但 FTS 表仍是
-- standalone：title 与 content_plain 在 chapter 和 chapter_fts 各存一份。
--
-- 本迁移把 FTS 改成 contentless（content='' + contentless_delete=1）：
--   - 只存倒排索引，不再存正文副本；
--   - 仍支持 MATCH 与 rank；
--   - 删除/更新继续按 V010 的 fts_rowid O(1) 执行；
--   - 片段生成本来就在 Rust 侧从 chapter.content_plain 做，不依赖 FTS snippet()。
--
-- 查询需要从「直接读 f.chapter_id / f.novel_id」改为
-- chapter_fts_map → chapter 的 join（见 db/search.rs）。

DROP TRIGGER IF EXISTS chapter_fts_ai;
DROP TRIGGER IF EXISTS chapter_fts_au;
DROP TRIGGER IF EXISTS chapter_fts_ad;

DROP TABLE IF EXISTS chapter_fts;

CREATE VIRTUAL TABLE chapter_fts USING fts5(
    chapter_id    UNINDEXED,
    novel_id      UNINDEXED,
    title,
    content_plain,
    tokenize = 'trigram',
    content = '',
    contentless_delete = 1
);

-- 确保 V010 的映射表存在并覆盖存量；重复执行是幂等的。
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
