//! 词库联动与入池规则的回归测试。
//!
//! 这些用例锁住三条曾经分叉的路径：
//! 1. 手动保存 / AI 提炼 / 同人合并都必须通过 `setting_tx` 产生同样的词库效果；
//! 2. 删除设定后不能继续提示已删角色，但共享的别名不能被误删；
//! 3. 语料扫描只补新词，不得把已有角色/设定词条降级成 `corpus`。

mod common;

use easy_writing_lib::db;
use easy_writing_lib::db::lexicon::{CATEGORY_CHARACTER, CATEGORY_CORPUS, CATEGORY_PLOT};

fn setup() -> (db::DbPool, String) {
    let dir = common::temp_dir("lexicon_indexing");
    let pool = db::init_db(dir).unwrap();
    let novel_id = {
        let conn = pool.get().unwrap();
        db::novel::create_novel(&conn, "词库测试", "").unwrap().id
    };
    (pool, novel_id)
}

fn term_category(pool: &db::DbPool, novel_id: &str, term: &str) -> Option<String> {
    let conn = pool.get().unwrap();
    db::lexicon::list_lexicon(&conn, novel_id)
        .unwrap()
        .into_iter()
        .find(|e| e.term == term)
        .map(|e| e.category)
}

#[test]
fn saving_a_character_indexes_name_and_aliases() {
    let (pool, novel_id) = setup();
    let conn = pool.get().unwrap();

    let ch = db::setting_tx::save_character_with_reason(
        &conn,
        None,
        &novel_id,
        "沈砚",
        r#"["小沈","沈师兄"]"#,
        "{}",
        "测试",
    )
    .unwrap();

    assert_eq!(term_category(&pool, &novel_id, "沈砚").as_deref(), Some(CATEGORY_CHARACTER));
    assert_eq!(term_category(&pool, &novel_id, "小沈").as_deref(), Some(CATEGORY_CHARACTER));
    assert_eq!(
        term_category(&pool, &novel_id, "沈师兄").as_deref(),
        Some(CATEGORY_CHARACTER)
    );
    assert_eq!(ch.name, "沈砚");
}

#[test]
fn saving_a_plot_indexes_its_title() {
    let (pool, novel_id) = setup();
    let conn = pool.get().unwrap();

    db::setting_tx::save_plot_with_reason(
        &conn,
        None,
        &novel_id,
        "第七秒的伏笔",
        "设定内容",
        "foreshadow",
        "planted",
        None,
        "测试",
    )
    .unwrap();

    // 修复前 save_plot 完全没有词库联动，只有手动「同步词库」才会出现。
    assert_eq!(
        term_category(&pool, &novel_id, "第七秒的伏笔").as_deref(),
        Some(CATEGORY_PLOT)
    );
}

#[test]
fn deleting_a_character_removes_only_its_own_terms() {
    let (pool, novel_id) = setup();
    let conn = pool.get().unwrap();

    let a = db::setting_tx::save_character_with_reason(
        &conn, None, &novel_id, "沈砚", "[]", "{}", "测试",
    )
    .unwrap();
    // 角色 B 把「沈砚」作为别名：删除 A 时这个词必须保留。
    db::setting_tx::save_character_with_reason(
        &conn,
        None,
        &novel_id,
        "李清",
        r#"["沈砚"]"#,
        "{}",
        "测试",
    )
    .unwrap();

    db::settings::delete_character(&conn, &a.id).unwrap();

    assert_eq!(
        term_category(&pool, &novel_id, "沈砚").as_deref(),
        Some(CATEGORY_CHARACTER),
        "仍被角色 B 当作别名使用的词不能被删除"
    );
    assert_eq!(term_category(&pool, &novel_id, "李清").as_deref(), Some(CATEGORY_CHARACTER));
}

#[test]
fn deleting_a_character_removes_its_unshared_terms() {
    let (pool, novel_id) = setup();
    let conn = pool.get().unwrap();

    let ch = db::setting_tx::save_character_with_reason(
        &conn, None, &novel_id, "张三", r#"["三哥"]"#, "{}", "测试",
    )
    .unwrap();
    assert!(term_category(&pool, &novel_id, "三哥").is_some());

    db::settings::delete_character(&conn, &ch.id).unwrap();
    assert_eq!(term_category(&pool, &novel_id, "张三"), None);
    assert_eq!(term_category(&pool, &novel_id, "三哥"), None);
}

#[test]
fn renaming_a_character_removes_the_old_term() {
    let (pool, novel_id) = setup();
    let conn = pool.get().unwrap();

    let ch = db::setting_tx::save_character_with_reason(
        &conn, None, &novel_id, "沈砚", "[]", "{}", "测试",
    )
    .unwrap();
    db::setting_tx::save_character_with_reason(
        &conn,
        Some(ch.id.clone()),
        &novel_id,
        "沈砚之",
        "[]",
        "{}",
        "测试",
    )
    .unwrap();

    assert_eq!(term_category(&pool, &novel_id, "沈砚"), None, "旧名字不应继续补全");
    assert_eq!(
        term_category(&pool, &novel_id, "沈砚之").as_deref(),
        Some(CATEGORY_CHARACTER)
    );
}

#[test]
fn removing_an_alias_removes_the_old_term() {
    let (pool, novel_id) = setup();
    let conn = pool.get().unwrap();

    let ch = db::setting_tx::save_character_with_reason(
        &conn,
        None,
        &novel_id,
        "沈砚",
        r#"["小沈","沈师兄"]"#,
        "{}",
        "测试",
    )
    .unwrap();
    assert!(term_category(&pool, &novel_id, "沈师兄").is_some());

    db::setting_tx::save_character_with_reason(
        &conn,
        Some(ch.id.clone()),
        &novel_id,
        "沈砚",
        r#"["小沈"]"#,
        "{}",
        "测试",
    )
    .unwrap();

    assert!(term_category(&pool, &novel_id, "小沈").is_some());
    assert_eq!(term_category(&pool, &novel_id, "沈师兄"), None, "删掉的别名不应继续补全");
}

#[test]
fn deleting_a_setting_preserves_user_curated_term_and_frequency() {
    let (pool, novel_id) = setup();
    let conn = pool.get().unwrap();

    // 用户先手工加了一个自定义词，后来同名角色出现又被删除。
    db::lexicon::upsert_lexicon_term(&conn, &novel_id, "沈砚", "custom", None).unwrap();
    db::lexicon::record_term_usage(&conn, &novel_id, "沈砚").unwrap();
    db::lexicon::record_term_usage(&conn, &novel_id, "沈砚").unwrap();

    let ch = db::setting_tx::save_character_with_reason(
        &conn, None, &novel_id, "沈砚", "[]", "{}", "测试",
    )
    .unwrap();
    db::settings::delete_character(&conn, &ch.id).unwrap();

    let entry = db::lexicon::list_lexicon(&conn, &novel_id)
        .unwrap()
        .into_iter()
        .find(|e| e.term == "沈砚")
        .expect("用户自定义词条不能被删除设定的操作带走");
    assert_eq!(entry.category, "custom");
    assert_eq!(entry.frequency, 3, "累计使用频率不能归零");
}


#[test]
fn shared_term_keeps_higher_priority_category_and_restores_after_delete() {
    let (pool, novel_id) = setup();
    let conn = pool.get().unwrap();

    // 剧情标题先占用同一个词，随后角色名也使用它：分类应提升为 character，
    // 而不是「剧情最后写入就变 plot」。
    let plot = db::setting_tx::save_plot_with_reason(
        &conn,
        None,
        &novel_id,
        "沈砚",
        "伏笔",
        "foreshadow",
        "planted",
        None,
        "测试",
    )
    .unwrap();
    let ch = db::setting_tx::save_character_with_reason(
        &conn, None, &novel_id, "沈砚", "[]", "{}", "测试",
    )
    .unwrap();
    assert_eq!(
        term_category(&pool, &novel_id, "沈砚").as_deref(),
        Some(CATEGORY_CHARACTER),
        "角色名优先级高于剧情标题"
    );

    // 删除角色后，剧情来源仍在，sync 应把分类恢复为 plot，而不是整条消失。
    db::settings::delete_character(&conn, &ch.id).unwrap();
    assert_eq!(
        term_category(&pool, &novel_id, "沈砚").as_deref(),
        Some(CATEGORY_PLOT),
        "高优先级来源删除后应回落到仍存在的低优先级来源"
    );
    assert!(db::settings::list_plots(&conn, &novel_id)
        .unwrap()
        .iter()
        .any(|p| p.id == plot.id));
}

#[test]
fn upsert_reports_real_source_and_never_downgrades_curated_category() {
    let (pool, novel_id) = setup();
    let conn = pool.get().unwrap();

    let created = db::lexicon::upsert_lexicon_term(
        &conn,
        &novel_id,
        "沈砚",
        CATEGORY_CHARACTER,
        Some("char-1"),
    )
    .unwrap();
    // 再以 corpus 写入：分类保持 character，source_id 保持 char-1。
    let updated = db::lexicon::upsert_lexicon_term(
        &conn,
        &novel_id,
        "沈砚",
        CATEGORY_CORPUS,
        None,
    )
    .unwrap();

    assert_eq!(created.id, updated.id);
    assert_eq!(updated.category, CATEGORY_CHARACTER);
    assert_eq!(updated.source_id.as_deref(), Some("char-1"));
    assert_eq!(
        term_category(&pool, &novel_id, "沈砚").as_deref(),
        Some(CATEGORY_CHARACTER)
    );
}

#[test]
fn corpus_scan_does_not_downgrade_existing_terms() {
    let (pool, novel_id) = setup();
    let conn = pool.get().unwrap();

    db::setting_tx::save_character_with_reason(
        &conn, None, &novel_id, "沈砚", "[]", "{}", "测试",
    )
    .unwrap();

    let volume_id = db::volume::create_volume(&conn, &novel_id, "第一卷", "").unwrap().id;
    let chapter = db::chapter::create_chapter(&conn, &novel_id, &volume_id, "第一章", "").unwrap();
    let plain = "沈砚沈砚沈砚沈砚走后，殿门合拢。";
    db::chapter::save_chapter_content(&conn, &chapter.id, "{}", plain, 10).unwrap();

    let extracted = db::lexicon::scan_and_extract_corpus_terms(&conn, &novel_id).unwrap();
    assert!(extracted > 0, "至少应提取出「沈砚」");

    assert_eq!(
        term_category(&pool, &novel_id, "沈砚").as_deref(),
        Some(CATEGORY_CHARACTER),
        "已分类的角色词条不能被语料扫描降级"
    );
}

/// 防回归：词库写入只能出现在两个地方 ——
/// - `db/lexicon.rs`（唯一实现）；
/// - `commands/mod.rs`（用户显式新增词条 / 批量导入）。
///
/// 设定写入（手动、AI、合并）必须经 `setting_tx`，否则 AI 路径会再次绕过词库。
#[test]
fn lexicon_upsert_is_confined_to_single_write_paths() {
    use std::path::Path;

    fn rs_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                rs_files(&path, out);
            } else if path.extension().map(|e| e == "rs").unwrap_or(false) {
                out.push(path);
            }
        }
    }

    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rs_files(&src, &mut files);

    let allowed = ["db/lexicon.rs", "commands/mod.rs"];
    let mut offenders = Vec::new();
    for file in files {
        let rel = file
            .strip_prefix(&src)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let text = std::fs::read_to_string(&file).unwrap();
        // 排除定义本身与注释说明。
        let has_call = text.lines().any(|line| {
            let t = line.trim_start();
            !t.starts_with("//") && t.contains("upsert_lexicon_term(")
        });
        if has_call && !allowed.contains(&rel.as_str()) {
            offenders.push(rel);
        }
    }

    assert!(
        offenders.is_empty(),
        "词库写入绕过了 setting_tx：{offenders:?}；设定保存必须走 db::setting_tx::save_*"
    );
}

#[test]
fn term_length_limits_are_category_specific_and_shared() {
    // 入池规则只有一个实现：1 字永远不行，超上限不行。
    assert!(!db::lexicon::is_indexable_term(CATEGORY_CHARACTER, "张"));
    assert!(db::lexicon::is_indexable_term(CATEGORY_CHARACTER, &"张".repeat(20)));
    assert!(!db::lexicon::is_indexable_term(CATEGORY_CHARACTER, &"张".repeat(21)));
    assert!(db::lexicon::is_indexable_term(CATEGORY_PLOT, &"伏".repeat(25)));
    assert!(!db::lexicon::is_indexable_term(CATEGORY_PLOT, &"伏".repeat(26)));
    assert!(db::lexicon::is_indexable_term(CATEGORY_CORPUS, &"语".repeat(8)));
    assert!(!db::lexicon::is_indexable_term(CATEGORY_CORPUS, &"语".repeat(9)));
}
