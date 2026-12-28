use crate::components::ai::chat_box::ChatBox;
use crate::components::editor::bubble_menu::BubbleMenu;
use crate::components::editor::editor_wrapper::EditorWrapper;
use crate::components::editor::status_bar::StatusBar;
use crate::components::editor::toolbar::EditorToolbar;
use crate::components::structure_panel::save_button::perform_save;
use crate::save_state::SaveStatus;
use crate::state::AppContext;
use crate::tauri_api::invoke_cmd;
use leptos::prelude::*;
use shared_types::Volume;

#[component]
pub fn WritingStage(app_ctx: AppContext) -> impl IntoView {
    let has_chapter = move || app_ctx.current_chapter.get().is_some();
    let current_status = move || {
        app_ctx
            .current_chapter
            .get()
            .map(|c| c.status)
            .unwrap_or_else(|| "draft".to_string())
    };
    let word_count = move || app_ctx.word_count.get();
    let reading_min = move || {
        let count = word_count();
        if count == 0 {
            0
        } else {
            (count as f64 / 400.0).ceil() as u32
        }
    };

    let set_status = move |next_status: &'static str| {
        if let Some(mut ch) = app_ctx.current_chapter.get() {
            if ch.status == next_status {
                return;
            }
            ch.status = next_status.to_string();
            app_ctx.current_chapter.set(Some(ch.clone()));

            let mut map = app_ctx.chapters_map.get();
            if let Some(item) = map.iter_mut().find(|h| h.id == ch.id) {
                item.status = next_status.to_string();
            }
            app_ctx.chapters_map.set(map);

            let cid = ch.id;
            let ctitle = ch.title;
            let csummary = ch.summary;
            let st = next_status.to_string();
            leptos::task::spawn_local(async move {
                let _ = invoke_cmd("update_chapter_meta")
                    .arg("id", cid)
                    .arg("title", ctitle)
                    .arg("summary", csummary)
                    .arg("status", st)
                    .send_unit()
                    .await;
            });
        }
    };

    let on_create_chapter = move |_| {
        if let Some(vol) = app_ctx.current_volume.get() {
            crate::components::structure_panel::chapter_list::create_chapter_in_volume(
                app_ctx, vol.id,
            );
        } else if let Some(first_vol) = app_ctx.volumes_list.get().first() {
            crate::components::structure_panel::chapter_list::create_chapter_in_volume(
                app_ctx,
                first_vol.id.clone(),
            );
        } else if let Some(novel) = app_ctx.current_novel.get() {
            let novel_id = novel.id;
            leptos::task::spawn_local(async move {
                if let Ok(new_vol) = invoke_cmd("create_volume")
                    .arg("novel_id", novel_id.clone())
                    .arg("title", "第一卷".to_string())
                    .arg("summary", "".to_string())
                    .send::<Volume>()
                    .await
                {
                    let vol_id = new_vol.id.clone();
                    app_ctx.volumes_list.update(|v| v.push(new_vol.clone()));
                    app_ctx.current_volume.set(Some(new_vol));
                    crate::components::structure_panel::chapter_list::create_chapter_in_volume(
                        app_ctx, vol_id,
                    );
                }
            });
        }
    };

    view! {
        <main class="folio-editor-pane flex-1 min-h-0 flex flex-col h-full text-[var(--text-primary)] overflow-hidden relative">
            // Folio serene metadata strip: status chips left, quiet save/metrics right
            <div class="shrink-0 h-11 px-5 sm:px-8 md:px-12 flex items-center justify-between gap-3 border-b border-[var(--border-color)]/60 select-none">
                <div class="flex items-center gap-1" role="group" aria-label="章节状态">
                    {[("draft", "草稿"), ("editing", "修改中"), ("finalized", "定稿")]
                        .into_iter()
                        .map(|(val, label)| {
                            view! {
                                <button
                                    type="button"
                                    class="folio-amber-chip"
                                    data-active=move || (current_status() == val).to_string()
                                    aria-pressed=move || current_status() == val
                                    on:click=move |_| set_status(val)
                                >
                                    {label}
                                </button>
                            }
                        })
                        .collect::<Vec<_>>()}
                </div>

                <button
                    type="button"
                    class="text-[11px] text-[var(--text-muted)] hover:text-[var(--text-secondary)] transition-colors cursor-pointer truncate"
                    title="点击立即保存当前章节 (⌘S)"
                    on:click=move |_| perform_save(app_ctx)
                >
                    {move || {
                        let status_text = match app_ctx.save_status.get() {
                            SaveStatus::Dirty => "未保存",
                            SaveStatus::Saving => "保存中…",
                            SaveStatus::Error => "保存失败",
                            SaveStatus::Saved => "已保存",
                        };
                        format!("{} · {} 字 · 约 {} 分钟阅读", status_text, word_count(), reading_min())
                    }}
                </button>
            </div>

            <EditorToolbar app_ctx=app_ctx />

            <div class="flex-1 min-h-0 relative flex flex-col">
                <div class=move || if has_chapter() { "flex-1 min-h-0 flex flex-col h-full" } else { "hidden" }>
                    <EditorWrapper app_ctx=app_ctx />
                </div>
                {move || {
                    if !has_chapter() {
                        Some(view! {
                            <div
                                class="flex-1 min-h-0 flex flex-col items-center justify-center text-center p-8 select-none"
                                role="status"
                                aria-live="polite"
                            >
                                <h3 class="text-base font-semibold text-[var(--text-primary)] mb-1.5">
                                    "当前没有打开的章节"
                                </h3>
                                <p class="text-xs text-[var(--text-muted)] mb-5 max-w-sm leading-relaxed">
                                    "请在顶部「目录」视图中选择章节，或点击下方按钮新建章节开始创作。"
                                </p>
                                <button
                                    type="button"
                                    class="folio-pill-btn h-9 px-5 text-xs font-semibold bg-[var(--folio-pill-active-bg)] text-[var(--folio-pill-active-fg)] border-transparent hover:opacity-90"
                                    on:click=on_create_chapter
                                >
                                    <span>"＋ 新建章节"</span>
                                </button>
                            </div>
                        })
                    } else {
                        None
                    }
                }}
            </div>
            <BubbleMenu app_ctx=app_ctx />
            <ChatBox app_ctx=app_ctx />
            <StatusBar app_ctx=app_ctx />
        </main>
    }
}
