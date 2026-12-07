//! Regression tests for the IPC argument-naming contract.
//!
//! The Leptos frontend serializes its `*Args` structs with **snake_case** field names
//! (`serde_wasm_bindgen` emits them verbatim and the Tauri JS layer forwards the payload
//! unchanged), so every command declares
//! `#[tauri::command(rename_all = "snake_case")]` and the backend looks up the same keys.
//!
//! Dropping that attribute makes every command with a multi-word parameter fail with
//! `invalid args \`novelId\` for command \`...\`: missing required key novelId` — which
//! silently breaks volume/chapter loading, all setting lists, AI features and, most
//! importantly, chapter saving (`content_plain` / `word_count`).
//!
//! Run: cargo test -p easy-writing-core --test ipc_argcase
use easy_writing_lib::db;
use std::sync::atomic::{AtomicUsize, Ordering};
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{mock_builder, mock_context, noop_assets, INVOKE_KEY};
use tauri::webview::InvokeRequest;
use tauri::Manager;

/// 递归收集 `src/commands/` 下所有 `.rs`。
///
/// 旧实现把文件清单写死在这里；新增命令模块若忘了登记，就会完全绕过
/// snake_case 检查，而 CI 仍是绿的。目录自动发现让「新增模块」自动纳入护栏。
fn command_sources() -> Vec<String> {
    fn walk(dir: &std::path::Path, out: &mut Vec<String>) {
        let entries = std::fs::read_dir(dir).expect("读取 commands 目录");
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().map(|e| e == "rs").unwrap_or(false) {
                out.push(std::fs::read_to_string(&path).expect("读取命令源文件"));
            }
        }
    }
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/commands");
    let mut sources = Vec::new();
    walk(&dir, &mut sources);
    sources.sort();
    assert!(!sources.is_empty(), "commands 目录扫描结果为空");
    sources
}

/// Every `#[tauri::command]` must declare the snake_case contract; a new command added
/// without it would silently reject the frontend payload.
#[test]
fn every_command_declares_snake_case() {
    let mut total = 0;
    let mut offenders = Vec::new();
    for src in command_sources() {
        for chunk in src.split("#[tauri::command").skip(1) {
            total += 1;
            if !chunk.starts_with("(rename_all = \"snake_case\")]") {
                offenders.push(chunk.lines().next().unwrap_or("").trim().to_string());
            }
        }
    }
    // 不再断言硬编码的 122：每次新增命令都要改测试常量，既没增加保障
    // 又让人习惯性改数字。命令是否被前端调用由 ipc_command_inventory 比对，
    // 是否注册进 generate_handler! 由同名测试比对。
    assert!(total > 0, "未扫描到任何 #[tauri::command]");
    assert!(
        offenders.is_empty(),
        "these commands are missing rename_all = \"snake_case\" and will reject the \
         frontend payload: {offenders:?}"
    );
}

/// Multi-word keys from the frontend must be accepted, and the camelCase form must not be
/// the contract we accidentally rely on.
#[test]
fn snake_case_multiword_args_are_the_contract() {
    let (app, novel_id) = app_with_pool();

    let vols = call(&app, "list_volumes", serde_json::json!({ "novel_id": novel_id }));
    assert!(vols.is_ok(), "list_volumes rejected: {vols:?}");

    let trash_camel = call(
        &app,
        "list_trash_items",
        serde_json::json!({ "novelId": novel_id }),
    );
    assert!(
        trash_camel.is_err(),
        "camelCase unexpectedly works — the frontend contract changed; update the Args structs"
    );
}

/// The full authoring flow using only the keys the UI sends.
#[test]
fn end_to_end_authoring_flow() {
    let (app, novel_id) = app_with_pool();

    let vol = call(
        &app,
        "create_volume",
        serde_json::json!({ "novel_id": novel_id, "title": "第一卷", "summary": "卷简介" }),
    )
    .expect("create_volume");
    let volume_id = vol["id"].as_str().unwrap().to_string();

    let ch = call(
        &app,
        "create_chapter",
        serde_json::json!({
            "novel_id": novel_id, "volume_id": volume_id,
            "title": "第一章", "summary": "章摘要"
        }),
    )
    .expect("create_chapter");
    let chapter_id = ch["id"].as_str().unwrap().to_string();

    // The save button / autosave path. `save_chapter_content` takes a Wry-typed
    // AppHandle so it cannot be registered on the MockRuntime; its argument contract is
    // covered by `every_command_declares_snake_case`, and the data path is exercised here.
    {
        let pool = app.state::<db::DbPool>();
        let conn = pool.get().unwrap();
        db::chapter::save_chapter_content(
            &conn,
            &chapter_id,
            "{\"type\":\"doc\",\"content\":[{\"type\":\"paragraph\",\"content\":[{\"type\":\"text\",\"text\":\"正文内容\"}]}]}",
            "正文内容",
            4,
        )
        .expect("save_chapter_content — without this the editor silently loses text");
    }

    let headers = call(
        &app,
        "list_chapter_headers",
        serde_json::json!({ "volume_id": volume_id }),
    )
    .expect("list_chapter_headers");
    assert_eq!(headers.as_array().unwrap().len(), 1);

    let full = call(&app, "get_chapter", serde_json::json!({ "id": chapter_id }))
        .expect("get_chapter");
    assert_eq!(full["word_count"], 4);
    assert_eq!(full["content_plain"], "正文内容");
}

/// 章节正文「写入 → 重新读出」的回环测试。
///
/// 覆盖范围说明（这是本仓库目前最大的覆盖空洞，值得写清楚）：
///
/// * 写入走 db::chapter::save_chapter_content，**不是** IPC 命令本身。
/// * 读出走真实 IPC 命令 get_chapter。
///
/// 为什么写入不能用 IPC 命令名调？因为 save_chapter_content 的首参是
/// tauri::AppHandle（即 AppHandle<Wry>），而 tauri 的实现是
///   impl<'de, R: Runtime> CommandArg<'de, R> for AppHandle<R>
/// —— R 必须与命令注册时的 Runtime 一致。AppHandle<Wry> 因此不满足
/// CommandArg<MockRuntime>，命令无法注册到 mock_builder 上（实测编译报错：
/// AppHandle 未实现 Deserialize / CommandArg<MockRuntime>）。
/// 仓库原有注释是对的，不要再去尝试取消它。
///
/// 想真正补上 IPC 层的写入覆盖，唯一出路是把 AppHandle 从该命令上摘掉
/// （例如让前端保存完成后再单独调一次提炼命令），属于行为改动，
/// 不在本次修正范围内。
///
/// 这个用例守的是：正文写入 SQLite 后，经 IPC 读出时
/// content（富文本 JSON）、content_plain、word_count 三者一致且可覆盖重写。
#[test]
fn save_then_reload_round_trip() {
    let (app, novel_id) = app_with_pool();

    let vol = call(
        &app,
        "create_volume",
        serde_json::json!({ "novel_id": novel_id, "title": "V", "summary": "" }),
    )
    .expect("create_volume");
    let volume_id = vol["id"].as_str().unwrap().to_string();

    let ch = call(
        &app,
        "create_chapter",
        serde_json::json!({
            "novel_id": novel_id, "volume_id": volume_id,
            "title": "第一章", "summary": ""
        }),
    )
    .expect("create_chapter");
    let chapter_id = ch["id"].as_str().unwrap().to_string();

    let doc = r#"{"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":"第一章正文"}]}]}"#;

    {
        let pool = app.state::<db::DbPool>();
        let conn = pool.get().unwrap();
        db::chapter::save_chapter_content(&conn, &chapter_id, doc, "第一章正文", 5)
            .expect("save_chapter_content 必须成功 —— 它失败就是编辑器静默丢字");
    }

    let full = call(&app, "get_chapter", serde_json::json!({ "id": chapter_id }))
        .expect("get_chapter");
    assert_eq!(full["content_plain"], "第一章正文");
    assert_eq!(full["word_count"], 5);
    assert_eq!(full["content"], doc, "富文本 JSON 必须原样回环，否则重开章节会掉格式");

    // 再存一次：覆盖而非追加，且内容仍可解析回同一份文档。
    // 章节保存以 doc 为唯一事实来源、字数与纯文本由服务端重算，
    // 因此第二次保存必须带着自洽的新 doc（文本与字数一致）。
    let doc_v2 =
        r#"{"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":"第一章正文（改）"}]}]}"#;
    {
        let pool = app.state::<db::DbPool>();
        let conn = pool.get().unwrap();
        db::chapter::save_chapter_content(&conn, &chapter_id, doc_v2, "第一章正文（改）", 8)
            .expect("重复保存必须成功");
    }

    let again = call(&app, "get_chapter", serde_json::json!({ "id": chapter_id }))
        .expect("get_chapter");
    assert_eq!(again["content_plain"], "第一章正文（改）");
    assert_eq!(again["word_count"], 8);
    assert_eq!(again["content"], doc_v2);
}

/// Settings panels: worldview / characters / plots / relations / trash all key off novel_id.
#[test]
fn settings_and_assets_write_paths() {
    let (app, novel_id) = app_with_pool();

    call(
        &app,
        "save_worldview",
        serde_json::json!({
            "id": null, "novel_id": novel_id,
            "group_name": "势力", "title": "青云宗", "content": "天下第一宗"
        }),
    )
    .expect("save_worldview");

    let wv = call(&app, "list_worldview", serde_json::json!({ "novel_id": novel_id }))
        .expect("list_worldview");
    assert_eq!(wv.as_array().unwrap().len(), 1);
    assert_eq!(wv[0]["group_name"], "势力");

    call(
        &app,
        "save_character",
        serde_json::json!({
            "id": null, "novel_id": novel_id,
            "name": "陈云舟", "aliases": "云舟", "profile": "主角"
        }),
    )
    .expect("save_character");

    let chars = call(&app, "list_characters", serde_json::json!({ "novel_id": novel_id }))
        .expect("list_characters");
    assert_eq!(chars.as_array().unwrap().len(), 1);

    call(
        &app,
        "save_plot",
        serde_json::json!({
            "id": null, "novel_id": novel_id, "title": "初现端倪",
            "content": "主线冲突", "kind": "foreshadow", "status": "planted", "chapter_id": null
        }),
    )
    .expect("save_plot");

    let plots = call(&app, "list_plots", serde_json::json!({ "novel_id": novel_id }))
        .expect("list_plots");
    assert_eq!(plots.as_array().unwrap().len(), 1);

    // 资产读取路径（原先本函数名为 settings_and_assets_write_paths，却没有任何
    // 一条资产调用——list_image_assets 因此长期没有参数键覆盖）。
    call(&app, "list_image_assets", serde_json::json!({ "novel_id": novel_id }))
        .expect("list_image_assets");
    call(
        &app,
        "list_deleted_image_assets",
        serde_json::json!({ "novel_id": novel_id }),
    )
    .expect("list_deleted_image_assets");
    call(&app, "list_trash_items", serde_json::json!({ "novel_id": novel_id }))
        .expect("list_trash_items");
    call(&app, "list_setting_changes", serde_json::json!({ "novel_id": novel_id }))
        .expect("list_setting_changes");
    call(&app, "empty_trash", serde_json::json!({ "novel_id": novel_id }))
        .expect("empty_trash");
}

/// Single-word parameters keep working (snake_case is a no-op for them).
#[test]
fn single_word_args_still_work() {
    let (app, _) = app_with_pool();
    assert!(call(&app, "list_novels", serde_json::json!({})).is_ok());
    call(
        &app,
        "set_app_setting",
        serde_json::json!({ "key": "k", "value": "v" }),
    )
    .unwrap();
    assert_eq!(
        call(&app, "get_app_setting", serde_json::json!({ "key": "k" })).unwrap(),
        serde_json::json!("v")
    );
}

fn call(
    app: &tauri::App<tauri::test::MockRuntime>,
    cmd: &str,
    body: serde_json::Value,
) -> Result<serde_json::Value, String> {
    static N: AtomicUsize = AtomicUsize::new(0);
    let label = format!("w{}", N.fetch_add(1, Ordering::SeqCst));
    let webview = tauri::WebviewWindowBuilder::new(app, label, Default::default())
        .build()
        .unwrap();
    let url: tauri::Url = if cfg!(windows) { "http://tauri.localhost" } else { "tauri://localhost" }.parse().unwrap();
    let res = tauri::test::get_ipc_response(
        &webview,
        InvokeRequest {
            cmd: cmd.into(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url,
            body: InvokeBody::Json(body),
            headers: Default::default(),
            invoke_key: INVOKE_KEY.to_string(),
        },
    );
    match res {
        Ok(b) => Ok(b.deserialize::<serde_json::Value>().unwrap()),
        Err(e) => Err(e.to_string()),
    }
}

static IPC_DIR_COUNTER: AtomicUsize = AtomicUsize::new(0);

fn app_with_pool() -> (tauri::App<tauri::test::MockRuntime>, String) {
    let count = IPC_DIR_COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("ew_ipc_{}_{}", std::process::id(), count));
    let _ = std::fs::remove_dir_all(&dir);
    let pool = db::init_db(dir).unwrap();

    let novel_id = {
        let conn = pool.get().unwrap();
        db::novel::create_novel(&conn, "T", "").unwrap().id
    };
    let app = mock_builder()
        .invoke_handler(tauri::generate_handler![
            easy_writing_lib::commands::list_novels,
            easy_writing_lib::commands::create_volume,
            easy_writing_lib::commands::list_volumes,
            easy_writing_lib::commands::create_chapter,
            easy_writing_lib::commands::list_chapter_headers,
            easy_writing_lib::commands::get_chapter,
            easy_writing_lib::commands::save_worldview,
            easy_writing_lib::commands::list_worldview,
            easy_writing_lib::commands::save_character,
            easy_writing_lib::commands::list_characters,
            easy_writing_lib::commands::save_plot,
            easy_writing_lib::commands::list_plots,
            easy_writing_lib::commands::list_image_assets,
            easy_writing_lib::commands::list_deleted_image_assets,
            easy_writing_lib::commands::list_trash_items,
            easy_writing_lib::commands::list_setting_changes,
            easy_writing_lib::commands::empty_trash,
            easy_writing_lib::commands::set_app_setting,
            easy_writing_lib::commands::get_app_setting,
        ])
        .build(mock_context(noop_assets()))
        .unwrap();
    app.manage(pool);
    (app, novel_id)
}
