use crate::components::common::modal::ModalShell;
use crate::save_state::SaveStatus;
use crate::bridge::tiptap;
use crate::components::ai::conflict_modal::ConflictModal;
use crate::components::ai::extraction_modal::ExtractionModal;
use crate::components::config::config_modal::ConfigModal;
use crate::components::config::update_modal::UpdateModal;
use crate::components::editor::asset_gallery::AssetGalleryModal;
use crate::components::editor::revision_modal::RevisionModal;
use crate::components::export::export_modal::ExportModal;
use crate::components::layout::folio_inspector::FolioInspector;
use crate::components::layout::folio_topbar::FolioTopBar;
use crate::components::layout::writing_stage::WritingStage;
use crate::components::novel::import_modal::ImportModal;
use crate::components::novel::novel_manager::NovelManagerModal;
use crate::components::search::command_palette::CommandPalette;
use crate::components::search::search_modal::SearchModal;
use crate::components::settings_panel::setting_changes_modal::SettingChangesModal;
use crate::components::settings_panel::trash_modal::TrashModal;
use crate::components::settings_panel::SettingsPanel;
use crate::components::structure_panel::chapter_list::do_switch_chapter;
use crate::components::structure_panel::save_button::{perform_save, perform_save_async};
use crate::save_state;
use crate::components::structure_panel::StructurePanel;
use crate::state::AppContext;
use crate::tauri_api::invoke_cmd;
use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use shared_types::AppUpdateInfo;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

#[component]
pub fn AppShell(app_ctx: AppContext) -> impl IntoView {
    // 只有应用壳真正挂载后才隐藏启动占位；WASM 或渲染失败时保留提示，
    // 避免出现“有背景、无界面”的静默空白。
    Effect::new(|_| {
        if let Some(fallback) = document().get_element_by_id("boot-fallback") {
            let _ = fallback.set_attribute("hidden", "");
        }
    });

    // Register global keyboard shortcut (Cmd+S / Ctrl+S / Cmd+F / Ctrl+F / Esc)
    //
    // 一个监听器处理全部全局快捷键：多个监听器各自 prevent_default 时，
    // 谁先谁后取决于注册顺序，容易互相抵消。集中在一处，优先级一目了然。
    Effect::new(move |_| {
        let ctx = app_ctx;
        let Some(document) = web_sys::window().and_then(|w| w.document()) else {
            return;
        };

        let key_listener = Closure::wrap(Box::new(move |event: web_sys::KeyboardEvent| {
            if (event.meta_key() || event.ctrl_key()) && event.key() == "s" {
                event.prevent_default();
                perform_save(ctx);
                return;
            }
            // 全局命令面板 (Cmd/Ctrl+K)
            if (event.meta_key() || event.ctrl_key()) && event.key().eq_ignore_ascii_case("k") {
                event.prevent_default();
                ctx.is_command_palette_open.update(|v| *v = !*v);
                return;
            }
            // 弹层的 Esc 由 ModalShell 的栈顶监听统一处理，这里不再重复关闭。
            // 专注/打字机模式（任务书 T11）：Ctrl/Cmd+Shift+F 切换两栏隐藏。
            // 必须在 Cmd/Ctrl+F 之前检查，否则会被搜索快捷键拦截。
            if (event.meta_key() || event.ctrl_key()) && event.shift_key() && event.key().eq_ignore_ascii_case("f") {
                event.prevent_default();
                ctx.is_focus_mode.update(|v| *v = !*v);
                return;
            }
            // 全书搜索（任务书 T09）。Ctrl/Cmd+F 与浏览器/WebView 自带的
            // 页内查找冲突，必须 prevent_default，否则会弹出 WebView 的查找框。
            if (event.meta_key() || event.ctrl_key()) && !event.shift_key() && event.key().eq_ignore_ascii_case("f") {
                event.prevent_default();
                ctx.is_search_open.set(true);
                return;
            }
            // 打字机模式：Ctrl/Cmd+Shift+T（无浏览器冲突）。
            if (event.meta_key() || event.ctrl_key()) && event.shift_key() && event.key().eq_ignore_ascii_case("t") {
                event.prevent_default();
                ctx.is_typewriter_mode.update(|v| *v = !*v);
            }
        }) as Box<dyn FnMut(web_sys::KeyboardEvent)>);

        if document
            .add_event_listener_with_callback("keydown", key_listener.as_ref().unchecked_ref())
            .is_ok()
        {
            key_listener.forget();
        }
    });

    // 专注模式（任务书 T11）：把开关反映到 body class 上，由 CSS 隐藏左右两栏。
    // 只切 class，不触碰编辑器实例 —— 与「切章不销毁编辑器」同一原则。
    Effect::new(move |_| {
        let focused = app_ctx.is_focus_mode.get();
        if let Some(document) = web_sys::window().and_then(|w| w.document()) {
            if let Some(body) = document.body() {
                if focused {
                    let _ = body.class_list().add_1("focus-mode");
                } else {
                    let _ = body.class_list().remove_1("focus-mode");
                }
            }
        }
    });

    // 小窗口采用覆盖式侧栏，正文始终占满可用宽度。进入/离开紧凑布局时
    // 临时保存并恢复用户的左右栏偏好，不把窗口尺寸写进持久化设置。
    let compact_active = RwSignal::new(false);
    let panels_before_compact = RwSignal::new(None::<(bool, bool)>);
    Effect::new(move |_| {
        let apply_layout = move || {
            let width = web_sys::window()
                .and_then(|w| w.inner_width().ok())
                .and_then(|v| v.as_f64())
                .unwrap_or(1360.0);
            if width < 1200.0 && !compact_active.get_untracked() {
                panels_before_compact.set(Some((
                    app_ctx.left_panel_open.get_untracked(),
                    app_ctx.right_panel_open.get_untracked(),
                )));
                compact_active.set(true);
                if app_ctx.left_panel_open.get_untracked() && app_ctx.right_panel_open.get_untracked() {
                    app_ctx.right_panel_open.set(false);
                }
            } else if width >= 1200.0 && compact_active.get_untracked() {
                if let Some((left, right)) = panels_before_compact.get_untracked() {
                    app_ctx.left_panel_open.set(left);
                    app_ctx.right_panel_open.set(right);
                }
                compact_active.set(false);
            }
        };
        apply_layout();
        let handle = window_event_listener(leptos::ev::resize, move |_| apply_layout());
        on_cleanup(move || handle.remove());
    });

    // 聚光灯聚焦模式：为 body 添加/移除 spotlight-active 类
    Effect::new(move |_| {
        let spotlight = app_ctx.is_spotlight_mode.get();
        if let Some(document) = web_sys::window().and_then(|w| w.document()) {
            if let Some(body) = document.body() {
                if spotlight {
                    let _ = body.class_list().add_1("spotlight-active");
                } else {
                    let _ = body.class_list().remove_1("spotlight-active");
                }
            }
        }
    });

    // 打字机模式（任务书 T11）：交给 Tiptap 桥在光标移动时把光标行滚到中部。
    Effect::new(move |_| {
        let enabled = app_ctx.is_typewriter_mode.get();
        tiptap::set_typewriter(enabled);
    });

    // 每日字数统计（任务书 T11）：切作品时拉取今日净增与目标。
    // 保存后由保存流程触发刷新（见 save_button.rs）。
    Effect::new(move |_| {
        let novel_id = app_ctx.current_novel.get().map(|n| n.id);
        leptos::task::spawn_local(async move {
            if let Some(nid) = novel_id {
                if let Ok(stat) = invoke_cmd("get_daily_stat")
                    .arg("novel_id", nid.clone())
                    .send::<shared_types::DailyStat>()
                    .await
                {
                    app_ctx.today_net_words.set(stat.net_words);
                }
            }
            if let Ok(goal) = invoke_cmd("get_daily_goal").send::<i64>().await {
                app_ctx.daily_goal.set(goal);
            }
        });
    });

    // 后台自动保存。
    //
    // 语义说明（重要）：这是一个**长驻循环**，不是响应式绑定。
    // auto_save_interval / save_status 都在 spawn_local 内部读取，
    // 因此改设置不会立刻重启循环，而是在下一拍轮询时生效 —— 这是刻意的，
    // 免得每次改设置都新起一个循环。
    //
    // 与旧实现的区别：
    //   1. 失败（"error"）后也会继续重试。旧实现只看 "dirty"，
    //      一旦进过 error 状态自动保存就永久停摆（磁盘满、库被锁都会走到那里）；
    //   2. 用 perform_save_async 真正 await 保存结束再判成败，
    //      不再靠固定 sleep 猜（慢请求会被误判为失败）；
    //   3. 连续失败达阈值后给出常驻告警，而不是只在按钮上变个颜色。
    Effect::new(move |_| {
        let ctx = app_ctx;
        leptos::task::spawn_local(async move {
            let mut failures: u32 = 0;
            loop {
                let wait_secs = save_state::auto_save_backoff_secs(
                    ctx.auto_save_interval.get_untracked(),
                    failures,
                );
                TimeoutFuture::new(wait_secs * 1000).await;

                match ctx.save_status.get_untracked() {
                    SaveStatus::Dirty | SaveStatus::Error => {
                        let outcome = perform_save_async(ctx).await;
                        if outcome == save_state::SaveOutcome::Saved
                            || outcome == save_state::SaveOutcome::EditedDuringSave
                        {
                            failures = 0;
                            ctx.save_alert.set(None);
                        } else {
                            failures += 1;
                            if failures >= 3 {
                                ctx.save_alert.set(Some(
                                    "自动保存已连续失败，请检查磁盘空间后手动保存（⌘S）".to_string(),
                                ));
                            }
                        }
                    }
                    SaveStatus::Saved | SaveStatus::Saving => {
                        failures = 0;
                    }
                }
            }
        });
    });

    // Background automatic update check on application launch (delayed 4 seconds)
    Effect::new(move |_| {
        let ctx = app_ctx;
        leptos::task::spawn_local(async move {
            TimeoutFuture::new(4000).await;
            let is_auto_enabled = if let Ok(Some(val)) = invoke_cmd("get_app_setting")
                .arg("key", shared_types::settings_keys::AUTO_CHECK_UPDATE.to_string())
                .send::<Option<String>>()
                .await
            {
                val != "false"
            } else {
                true
            };

            if is_auto_enabled {
                if let Ok(info) = invoke_cmd("check_app_update")
                    .arg("force", false)
                    .send::<AppUpdateInfo>()
                    .await
                {
                    if info.has_update {
                        ctx.available_update.set(Some(info));
                        ctx.has_update_badge.set(true);
                    }
                }
            }
        });
    });

    view! {
        <div class="folio-frame bg-transparent text-[var(--text-primary)]" data-tauri-drag-region="">
            <div class="folio-window app-shell">
            // 密钥缺失提示条。
            //
            // 换设备后本机钥匙串里通常没有那些密钥。若不提示，作者会以为
            // 是网络或服务端的问题，去查代理、查账号 —— 而真正的原因是
            // 「这台机器上没有那条密钥」。
            {move || {
                let missing = app_ctx.missing_keys.get();
                if missing.is_empty() {
                    return view! { <div></div> }.into_any();
                }
                let llm: Vec<String> = missing
                    .iter()
                    .filter(|k| k.scope == "llm_profile")
                    .map(|k| k.name.clone())
                    .collect();
                let webdav: Vec<String> = missing
                    .iter()
                    .filter(|k| k.scope == "webdav")
                    .map(|k| k.name.clone())
                    .collect();
                let target_tab = if !llm.is_empty() { "llm" } else { "webdav" };
                let mut parts: Vec<String> = Vec::new();
                if !llm.is_empty() {
                    parts.push(format!("模型接口：{}", llm.join("、")));
                }
                if !webdav.is_empty() {
                    parts.push(format!("WebDAV 密码：{}", webdav.join("、")));
                }
                view! {
                    <div class="flex shrink-0 items-center justify-between gap-3 border-b border-[var(--danger-border)] bg-[var(--danger-soft)] px-4 py-2 text-xs text-[var(--danger-color)]">
                        <span>
                            "本机钥匙串里缺少密钥（换设备后常见），相关功能会被拦截："
                            {parts.join("；")}
                        </span>
                        <button
                            class="shrink-0 rounded-md bg-[var(--danger-color)] px-2.5 py-1 font-medium text-[var(--text-inverse)] transition-opacity hover:opacity-90 cursor-pointer"
                            on:click=move |_| {
                                app_ctx.config_active_tab.set(target_tab.to_string());
                                app_ctx.is_config_open.set(true);
                            }
                        >
                            "去填写密钥"
                        </button>
                    </div>
                }.into_any()
            }}

            // 跨设备冲突提示条。
            //
            // 退出应用时的静默同步遇到冲突会**跳过**而不是弹窗（弹窗会把
            // 「关掉应用」变成「必须先处理冲突」），因此提示被记在设备状态里，
            // 等下次启动时在这里告诉作者。
            {move || {
                let Some(notice) = app_ctx.pending_sync_notice.get() else {
                    return view! { <div></div> }.into_any();
                };
                let remote_name = if notice.remote_device_name.trim().is_empty() {
                    notice.remote_device_id.clone()
                } else {
                    notice.remote_device_name.clone()
                };
                view! {
                    <div class="flex shrink-0 items-center justify-between gap-3 border-b border-[var(--warning-border)] bg-[var(--warning-soft)] px-4 py-2 text-xs text-[var(--warning-color)]">
                        <span>
                            "上次退出时检测到其它设备（" {remote_name} "）写入了更新的备份（" {notice.remote_filename.clone()} "），本次同步已跳过，远端未被覆盖。"
                        </span>
                        <span class="flex items-center gap-2 shrink-0">
                            <button
                                class="rounded-md bg-[var(--warning-color)] px-2.5 py-1 font-medium text-[var(--text-inverse)] transition-opacity hover:opacity-90 cursor-pointer"
                                on:click=move |_| {
                                    app_ctx.config_active_tab.set("webdav".to_string());
                                    app_ctx.is_config_open.set(true);
                                }
                            >
                                "去处理"
                            </button>
                            <button
                                class="rounded-md border border-[var(--warning-border)] bg-[var(--surface-raised)] px-2.5 py-1 font-medium text-[var(--warning-color)] transition-colors hover:bg-[var(--surface-subtle)] cursor-pointer"
                                on:click=move |_| {
                                    leptos::task::spawn_local(async move {
                                        let _ = crate::tauri_api::invoke_cmd("sync_clear_device_notice")
                                            .send_unit()
                                            .await;
                                        app_ctx.pending_sync_notice.set(None);
                                    });
                                }
                            >
                                "忽略"
                            </button>
                        </span>
                    </div>
                }.into_any()
            }}

            {move || {
                let Some(message) = app_ctx.save_alert.get() else {
                    return view! { <div></div> }.into_any();
                };
                view! {
                    <div class="flex shrink-0 items-center justify-between gap-3 border-b border-[var(--danger-border)] bg-[var(--danger-soft)] px-4 py-2 text-xs font-medium text-[var(--danger-color)]" role="alert">
                        <span>{message}</span>
                        <button
                            class="shrink-0 rounded-md border border-[var(--danger-border)] px-2.5 py-1 font-medium transition-colors hover:bg-[var(--danger-soft)] cursor-pointer"
                            on:click=move |_| perform_save(app_ctx)
                        >
                            "重试保存"
                        </button>
                    </div>
                }.into_any()
            }}

            <FolioTopBar app_ctx=app_ctx />

            <div class="app-workspace relative flex min-h-0 w-full flex-1 flex-row overflow-hidden">
                // Write mode stays mounted to preserve Tiptap single-instance state
                <div class=move || {
                    if app_ctx.active_view.get() == "write" {
                        "flex min-h-0 w-full flex-1 flex-row overflow-hidden"
                    } else {
                        "hidden"
                    }
                }>
                    <WritingStage app_ctx=app_ctx />
                    <FolioInspector app_ctx=app_ctx />
                </div>

                // Settings / Worldbuilding centered Folio view (Sparks equivalent)
                <div class=move || {
                    if app_ctx.active_view.get() == "settings" {
                        "folio-secondary-stage flex min-h-0 w-full flex-1 justify-center overflow-hidden p-5 md:p-8"
                    } else {
                        "hidden"
                    }
                }>
                    <div class="folio-embedded-panel w-full max-w-[920px] h-full rounded-2xl border border-[var(--border-color)] bg-[var(--folio-card-bg)] overflow-hidden flex flex-col">
                        <SettingsPanel app_ctx=app_ctx />
                    </div>
                </div>

                // Structure / Queue centered Folio view
                <div class=move || {
                    if app_ctx.active_view.get() == "structure" {
                        "folio-secondary-stage flex min-h-0 w-full flex-1 justify-center overflow-hidden p-5 md:p-8"
                    } else {
                        "hidden"
                    }
                }>
                    <div class="folio-embedded-panel w-full max-w-[900px] h-full rounded-2xl border border-[var(--border-color)] bg-[var(--folio-card-bg)] overflow-hidden flex flex-col">
                        <StructurePanel app_ctx=app_ctx />
                    </div>
                </div>

            <ConfigModal is_open=app_ctx.is_config_open app_ctx=app_ctx />

            <UpdateModal is_open=app_ctx.is_update_modal_open app_ctx=app_ctx />

            <RevisionModal is_open=app_ctx.is_revisions_modal_open app_ctx=app_ctx />

            <AssetGalleryModal app_ctx=app_ctx />

            <SettingChangesModal is_open=app_ctx.is_setting_changes_modal_open app_ctx=app_ctx />

            <TrashModal is_open=app_ctx.is_trash_modal_open app_ctx=app_ctx />
            <NovelManagerModal app_ctx=app_ctx />

            <ImportModal is_open=app_ctx.is_import_modal_open app_ctx=app_ctx />

            <ExportModal app_ctx=app_ctx />

            <SearchModal app_ctx=app_ctx />
            <CommandPalette app_ctx=app_ctx />

            <ExtractionModal
                app_ctx=app_ctx
                is_open=app_ctx.is_extract_modal_open
                candidates=app_ctx.extraction_candidates
                is_extracting=app_ctx.is_extracting
            />

            <ConflictModal
                is_open=app_ctx.is_conflict_modal_open
                conflict_info=app_ctx.current_conflict
                chapter=app_ctx.current_chapter
                on_update_setting_and_continue=move |new_setting: String| {
                    if let (Some(novel), Some(conflict)) = (app_ctx.current_novel.get(), app_ctx.current_conflict.get()) {
                        let nid = novel.id;
                        let cid = app_ctx.current_chapter.get().map(|c| c.id);
                        let mod_name = conflict.setting_module.clone();
                        let title = conflict.setting_title.clone();
                        let reason = conflict.reason.clone();
                        let new_val = new_setting.clone();
                        leptos::task::spawn_local(async move {
                            let res = invoke_cmd("apply_conflict_setting_update")
                                .arg("novel_id", nid)
                                .opt("chapter_id", cid)
                                .arg("setting_module", mod_name)
                                .arg("setting_title", title)
                                .arg("new_content", new_val)
                                .arg("reason", format!("AI冲突消除覆盖: {}", reason))
                                .send_unit()
                                .await;
                            if res.is_ok() {
                                if let Some(text) = app_ctx.pending_conflict_text.get() {
                                    crate::bridge::tiptap::insert_at_cursor(&text);
                                    app_ctx.mark_editor_dirty();
                                    app_ctx.pending_conflict_text.set(None);
                                }
                            } else {
                                web_sys::console::error_1(&"设定库更新失败，已终止正文写入以保证一致性".into());
                                app_ctx.save_alert.set(Some("设定库更新失败，正文插入已取消以避免数据不一致".to_string()));
                            }
                        });
                    }
                }
                on_rewrite_without_conflict=move || {
                    app_ctx.pending_conflict_text.set(None);
                }
                on_force_apply=move || {
                    if let Some(text) = app_ctx.pending_conflict_text.get() {
                        crate::bridge::tiptap::insert_at_cursor(&text);
                        app_ctx.mark_editor_dirty();
                        app_ctx.pending_conflict_text.set(None);
                    }
                }
                // 「本章忽略此类提示」：先把忽略签名落库，成功后才插入正文。
                // 失败时不写入，否则作者会以为「已经忽略」，下次同章又弹一次。
                on_ignore_this_kind=move || {
                    let Some(novel) = app_ctx.current_novel.get() else { return };
                    let Some(conflict) = app_ctx.current_conflict.get() else { return };
                    let Some(chapter) = app_ctx.current_chapter.get() else { return };
                    let signature = conflict.ignore_signature.clone();
                    let label = conflict.ignore_label.clone();
                    if signature.is_empty() {
                        return;
                    }
                    leptos::task::spawn_local(async move {
                        let res = invoke_cmd("ignore_chapter_conflict")
                            .arg("novel_id", novel.id)
                            .arg("chapter_id", chapter.id)
                            .arg("signature", signature)
                            .arg("label", label)
                            .send_unit()
                            .await;
                        match res {
                            Ok(()) => {
                                if let Some(text) = app_ctx.pending_conflict_text.get() {
                                    crate::bridge::tiptap::insert_at_cursor(&text);
                                    app_ctx.mark_editor_dirty();
                                    app_ctx.pending_conflict_text.set(None);
                                }
                            }
                            Err(e) => {
                                web_sys::console::error_1(
                                    &format!("[冲突忽略] 记录失败：{e}").into(),
                                );
                                app_ctx.save_alert.set(Some(
                                    "未能记录「本章忽略此类提示」，正文未写入，请重试".to_string(),
                                ));
                            }
                        }
                    });
                }
            />

            // Unsaved changes confirm modal
            {move || {
                if app_ctx.is_unsaved_modal_open.get() {
                    let target_title = app_ctx
                        .pending_switch_chapter
                        .get()
                        .map(|c| c.title)
                        .unwrap_or_else(|| "目标章节".to_string());

                    let target_id = app_ctx
                        .pending_switch_chapter
                        .get()
                        .map(|c| c.id)
                        .unwrap_or_default();

                    let target_id_save = target_id.clone();
                    let target_id_discard = target_id.clone();
                    let is_saving_in_modal = RwSignal::new(false);
                    let modal_error = RwSignal::new(Option::<String>::None);

                    view! {
                        <ModalShell on_close=Callback::new(move |_| { app_ctx.pending_switch_chapter.set(None); app_ctx.is_unsaved_modal_open.set(false); }) overlay="z-50 items-center justify-center bg-black/30 p-4 backdrop-blur-md select-none sm:p-6" aria_label="未保存修改提示".to_string()>
                            <div class="surface-modal lg-modal w-full max-w-md p-6 space-y-4 animate-in fade-in zoom-in-95">
                                <div class="flex items-center gap-3 text-[var(--warning-color)]">
                                    <span class="flex h-8 w-8 items-center justify-center rounded-full border border-current text-sm font-bold">"!"</span>
                                    <h3 class="font-bold text-base text-[var(--text-primary)]">"未保存修改提示"</h3>
                                </div>
                                <p class="text-xs leading-relaxed text-[var(--text-secondary)]">
                                    {move || {
                                        let status = app_ctx.save_status.get();
                                        if status == SaveStatus::Error {
                                            "当前章节此前保存失败，修改内容尚未持久化到磁盘。切换至目标章节前，请务必选择处理方式："
                                        } else if status == SaveStatus::Saving {
                                            "当前正文正在保存中。切换至目标章节前，请选择处理方式："
                                        } else {
                                            "当前章节有尚未保存的正文内容。切换至「"
                                        }
                                    }}
                                    {move || {
                                        let status = app_ctx.save_status.get();
                                        if status != SaveStatus::Error && status != SaveStatus::Saving {
                                            view! { <span class="font-bold text-[var(--text-primary)]">{target_title.clone()}</span> "」前，请选择处理方式：" }.into_any()
                                        } else {
                                            view! { <span class="font-bold text-[var(--text-primary)]">{format!("「{}」", target_title)}</span> }.into_any()
                                        }
                                    }}
                                </p>

                                {move || {
                                    if let Some(err) = modal_error.get() {
                                        view! {
                                            <div class="rounded-lg border border-[var(--danger-border)] bg-[var(--danger-soft)] p-3 text-xs font-medium leading-relaxed text-[var(--danger-color)]">
                                                {err}
                                            </div>
                                        }.into_any()
                                    } else {
                                        view! { <div></div> }.into_any()
                                    }
                                }}

                                <div class="flex items-center justify-end gap-2 pt-2 text-xs">
                                    <button
                                        class="lg-btn h-9 px-4 text-[var(--text-secondary)] disabled:opacity-50 disabled:cursor-not-allowed"
                                        disabled=move || is_saving_in_modal.get()
                                        on:click=move |_| {
                                            app_ctx.pending_switch_chapter.set(None);
                                            app_ctx.is_unsaved_modal_open.set(false);
                                        }
                                    >
                                        "取消"
                                    </button>
                                    <button
                                        class="lg-btn-danger h-9 px-4 font-medium disabled:opacity-50 disabled:cursor-not-allowed"
                                        disabled=move || is_saving_in_modal.get()
                                        on:click={
                                            let tid = target_id_discard.clone();
                                            move |_| {
                                                app_ctx.is_unsaved_modal_open.set(false);
                                                app_ctx.pending_switch_chapter.set(None);
                                                app_ctx.save_status.set(crate::save_state::SaveStatus::Saved);
                                                do_switch_chapter(app_ctx, tid.clone());
                                            }
                                        }
                                    >
                                        "放弃修改"
                                    </button>
                                    <button
                                        class="lg-btn-tinted h-9 px-4 font-semibold disabled:opacity-50 disabled:cursor-wait"
                                        disabled=move || is_saving_in_modal.get()
                                        on:click={
                                            let tid = target_id_save.clone();
                                            move |_| {
                                                let tid = tid.clone();
                                                is_saving_in_modal.set(true);
                                                modal_error.set(None);
                                                leptos::task::spawn_local(async move {
                                                    let mut outcome = crate::components::structure_panel::save_button::perform_save_async(app_ctx).await;
                                                    if outcome == crate::save_state::SaveOutcome::EditedDuringSave {
                                                        outcome = crate::components::structure_panel::save_button::perform_save_async(app_ctx).await;
                                                    }
                                                    is_saving_in_modal.set(false);

                                                    if outcome == crate::save_state::SaveOutcome::Saved {
                                                        app_ctx.is_unsaved_modal_open.set(false);
                                                        app_ctx.pending_switch_chapter.set(None);
                                                        do_switch_chapter(app_ctx, tid);
                                                    } else if outcome == crate::save_state::SaveOutcome::EditedDuringSave {
                                                        modal_error.set(Some("保存期间检测到持续输入，请稍候片刻后再次点击保存并切换".to_string()));
                                                    } else {
                                                        modal_error.set(Some("正文保存失败，已拦截切章操作以防丢失稿件！请检查磁盘后重试，或选择放弃修改。".to_string()));
                                                        web_sys::console::error_1(&"切章前保存失败，已拦截切章操作以防丢稿".into());
                                                    }
                                                });
                                            }
                                        }
                                    >
                                        {move || if is_saving_in_modal.get() { "保存中..." } else { "保存并切换" }}
                                    </button>
                                </div>
                            </div>
                        </ModalShell>
                    }.into_any()
                } else {
                    view! { <div></div> }.into_any()
                }
            }}
            </div>
            </div>
        </div>
    }
}
