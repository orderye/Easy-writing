use crate::bridge::tiptap;
use crate::state::AppContext;
use crate::tauri_api::invoke_cmd;
use leptos::prelude::*;
use shared_types::LexiconEntry;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

#[component]
pub fn EditorWrapper(app_ctx: AppContext) -> impl IntoView {
    // Mount editor on client side once DOM element is present
    Effect::new(move |_| {
        if !app_ctx.is_editor_mounted.get() {
            let initial_json = app_ctx
                .current_chapter
                .get()
                .map(|c| c.content)
                .unwrap_or_else(|| "{}".to_string());

            let on_update = {
                let app_ctx = app_ctx;
                Closure::wrap(Box::new(move || {
                    // 唯一入口：自增 edit_seq、置 dirty、刷新字数。
                    // 保存完成时会比对序号，判断保存期间是否又有输入。
                    app_ctx.mark_editor_dirty();
                }) as Box<dyn FnMut()>)
            };

            let mounted = tiptap::mount_editor(
                "tiptap-editor-root",
                &initial_json,
                on_update.as_ref().unchecked_ref(),
            );

            if mounted {
                on_update.forget(); // Keep the closure alive for the lifecycle of the editor

                // Register ghost completion acceptance callback
                let on_term_accepted = {
                    let current_novel = app_ctx.current_novel;
                    Closure::wrap(Box::new(move |term: String| {
                        if let Some(novel) = current_novel.get_untracked() {
                            let novel_id = novel.id;
                            leptos::task::spawn_local(async move {
                                let _ = invoke_cmd("record_lexicon_usage")
                                    .arg("novel_id", novel_id)
                                    .arg("term", term)
                                    .send_unit()
                                    .await;
                            });
                        }
                    }) as Box<dyn FnMut(String)>)
                };
                tiptap::on_lexicon_term_accepted(on_term_accepted.as_ref().unchecked_ref());
                on_term_accepted.forget();

                app_ctx.is_editor_mounted.set(true);

                // 挂载时初始正文无法识别（格式损坏）：编辑器里挂的是空文档，
                // 但原文还完整躺在数据库里。把初始正文记为 pending 并告警 ——
                // 保存入口有 pending 守卫，会拦下后续保存，原文不会被覆盖。
                if let Some(err) = tiptap::content_load_error() {
                    app_ctx
                        .pending_editor_content
                        .set(Some(initial_json.clone()));
                    app_ctx.save_alert.set(Some(format!(
                        "{err} 已阻止覆盖保存，原文仍保存在数据库中。"
                    )));
                    if let Some(ch) = app_ctx.current_chapter.get_untracked() {
                        app_ctx.word_count.set(ch.word_count as u32);
                    }
                } else {
                    app_ctx.word_count.set(tiptap::get_word_count());

                    // 挂载前若已有被 set_content 拒绝的正文，在这里补装。
                    // 不做这件事的话，编辑器未就绪时切章会让用户看到空白编辑区。
                    if let Some(pending) = app_ctx.pending_editor_content.get_untracked() {
                        if tiptap::set_content(&pending) {
                            app_ctx.pending_editor_content.set(None);
                            app_ctx.word_count.set(tiptap::get_word_count());
                        } else {
                            // 回放失败：保留 pending 继续拦住保存并告警，
                            // 不能像旧实现那样无条件清掉 pending（那会放行
                            // 空编辑器覆盖原章节）。
                            let msg = tiptap::content_load_error().unwrap_or_else(|| {
                                "编辑器未能装载章节正文，已阻止保存以免覆盖原文。".to_string()
                            });
                            app_ctx.pending_editor_content.set(Some(pending));
                            app_ctx.save_alert.set(Some(msg));
                            if let Some(ch) = app_ctx.current_chapter.get_untracked() {
                                app_ctx.word_count.set(ch.word_count as u32);
                            }
                        }
                    }
                }
            }
        }
    });

    // Effect: Load lexicon whenever current novel or lexicon_version changes
    Effect::new(move |_| {
        let _version = app_ctx.lexicon_version.get();
        if let Some(novel) = app_ctx.current_novel.get() {
            let novel_id = novel.id;
            leptos::task::spawn_local(async move {
                let list_res = invoke_cmd("list_lexicon")
                    .arg("novel_id", novel_id.clone())
                    .send::<Vec<LexiconEntry>>()
                    .await;

                match list_res {
                    Ok(list) => {
                        if list.is_empty() {
                            // Automatically initialize lexicon from settings & chapters
                            let _ = invoke_cmd("sync_lexicon_from_novel")
                                .arg("novel_id", novel_id.clone())
                                .send::<usize>()
                                .await;
                            // Fetch again
                            if let Ok(refreshed) = invoke_cmd("list_lexicon")
                                .arg("novel_id", novel_id)
                                .send::<Vec<LexiconEntry>>()
                                .await
                            {
                                if let Ok(json_str) = serde_json::to_string(&refreshed) {
                                    tiptap::set_lexicon(&json_str);
                                }
                            }
                        } else if let Ok(json_str) = serde_json::to_string(&list) {
                            tiptap::set_lexicon(&json_str);
                        }
                    }
                    Err(e) => {
                        web_sys::console::warn_1(
                            &format!("[EditorWrapper] Failed to fetch lexicon: {:?}", e).into(),
                        );
                    }
                }
            });
        }
    });

    // Effect: Sync ghost completion enabled flag with bridge
    Effect::new(move |_| {
        let enabled = app_ctx.is_ghost_completion_enabled.get();
        tiptap::set_ghost_completion_enabled(enabled);
    });

    let chapter_title = move || {
        app_ctx
            .current_chapter
            .get()
            .map(|c| c.title)
            .unwrap_or_default()
    };

    view! {
        <div
            class="folio-editor-surface flex-1 min-h-0 overflow-y-auto px-5 sm:px-8 md:px-14 py-7 md:py-10 bg-transparent cursor-text flex justify-center"
            role="region"
            aria-label="章节正文"
            aria-busy=move || !app_ctx.is_editor_mounted.get()
        >
            <div class="w-full max-w-[740px] min-h-full">
                {move || {
                    let title = chapter_title();
                    if !title.is_empty() {
                        view! {
                            <h1 class="text-2xl md:text-[28px] font-bold tracking-tight leading-snug text-[var(--text-primary)] mb-6 select-text">
                                {title}
                            </h1>
                        }.into_any()
                    } else {
                        view! { <div></div> }.into_any()
                    }
                }}
                <div id="tiptap-editor-root" class="w-full min-h-full pb-32" aria-label="编辑区"></div>
                {move || {
                    if !app_ctx.is_editor_mounted.get() {
                        view! {
                            <div class="flex items-center justify-center py-16 text-sm text-[var(--text-muted)]" role="status" aria-live="polite">
                                "正在准备编辑器…"
                            </div>
                        }.into_any()
                    } else {
                        view! { <div></div> }.into_any()
                    }
                }}
            </div>
        </div>
    }
}
