use crate::state::AppContext;
use crate::tauri_api::invoke_cmd;
use leptos::prelude::*;

#[component]
pub fn ChapterNav(app_ctx: AppContext) -> impl IntoView {
    let more_open = RwSignal::new(false);
    let volume_title = move || {
        app_ctx
            .current_volume
            .get()
            .map(|v| v.title)
            .unwrap_or_else(|| "默认卷".to_string())
    };

    let chapter_title = move || {
        app_ctx
            .current_chapter
            .get()
            .map(|c| c.title)
            .unwrap_or_else(|| "请选择或新建章节".to_string())
    };

    let novel_title = move || {
        app_ctx
            .current_novel
            .get()
            .map(|n| n.title)
            .unwrap_or_else(|| "Easy-writing".to_string())
    };

    // Quick switch to previous chapter
    let on_prev_chapter = move |_| {
        let headers = app_ctx.chapters_map.get();
        if let Some(curr) = app_ctx.current_chapter.get() {
            if let Some(idx) = headers.iter().position(|h| h.id == curr.id) {
                if idx > 0 {
                    crate::components::structure_panel::chapter_list::request_switch_chapter(
                        app_ctx,
                        headers[idx - 1].clone(),
                    );
                }
            }
        }
    };

    // Quick switch to next chapter
    let on_next_chapter = move |_| {
        let headers = app_ctx.chapters_map.get();
        if let Some(curr) = app_ctx.current_chapter.get() {
            if let Some(idx) = headers.iter().position(|h| h.id == curr.id) {
                if idx + 1 < headers.len() {
                    crate::components::structure_panel::chapter_list::request_switch_chapter(
                        app_ctx,
                        headers[idx + 1].clone(),
                    );
                }
            }
        }
    };

    let refresh_candidates = move || {
        if let Some(novel) = app_ctx.current_novel.get() {
            let nid = novel.id;
            leptos::task::spawn_local(async move {
                if let Ok(cands) = invoke_cmd("list_extraction_candidates")
                    .arg("novel_id", nid)
                    .send::<Vec<shared_types::ExtractionCandidate>>()
                    .await
                {
                    app_ctx.extraction_candidates.set(cands);
                }
            });
        }
    };

    Effect::new(move |_| {
        let _ = app_ctx.current_chapter.get();
        refresh_candidates();
    });

    let cand_count = move || app_ctx.extraction_candidates.get().len();

    let on_click_extract = move |_| {
        let count = cand_count();
        if count > 0 {
            app_ctx.is_extract_modal_open.set(true);
        } else if let (Some(novel), Some(chapter)) =
            (app_ctx.current_novel.get(), app_ctx.current_chapter.get())
        {
            let nid = novel.id;
            let cid = chapter.id;
            app_ctx.is_extract_modal_open.set(true);
            app_ctx.is_extracting.set(true);
            leptos::task::spawn_local(async move {
                // 命令返回 ExtractionOutcome，不是 Vec<ExtractionCandidate>。
                // 旧写法按 Vec 反序列化必然失败，而且 if let Ok 把错误吞掉，
                // 表现为「点了提炼但候选永远不刷新、失败也看不见」。
                match invoke_cmd("trigger_chapter_extract")
                    .arg("novel_id", nid)
                    .arg("chapter_id", cid)
                    .send::<shared_types::ExtractionOutcome>()
                    .await
                {
                    Ok(outcome) => {
                        let failure = outcome.summarize();
                        app_ctx.extraction_candidates.set(outcome.candidates);
                        if let Some(msg) = failure {
                            app_ctx.save_alert.set(Some(msg));
                        }
                    }
                    Err(err) => {
                        app_ctx.save_alert.set(Some(format!("提炼请求失败：{err}")));
                    }
                }
                app_ctx.is_extracting.set(false);
            });
        }
    };

    view! {
        <div class="h-11 border-b border-[var(--border-color)] surface-panel px-2 md:px-4 flex items-center justify-between gap-2 select-none z-20 shrink-0">
            <div class="flex items-center gap-1 md:gap-2 min-w-0 flex-1">
                {move || {
                    if !app_ctx.left_panel_open.get() {
                        view! {
                            <button
                                type="button"
                                class="h-8 shrink-0 px-2 text-xs font-semibold rounded-md surface-subtle hover:bg-[var(--surface-raised)] text-[var(--text-secondary)] transition-colors border border-[var(--border-color)] cursor-pointer"
                                aria-label="展开设定库"
                                title="展开设定库"
                                on:click=move |_| app_ctx.left_panel_open.set(true)
                            >
                                <span class="hidden lg:inline">"设定"</span>
                                <span class="lg:hidden" aria-hidden="true">"‹"</span>
                            </button>
                            <span class="hidden xl:inline max-w-32 truncate text-xs font-semibold text-[var(--text-secondary)]" title=novel_title>
                                {novel_title}
                            </span>
                        }.into_any()
                    } else {
                        view! { <span></span> }.into_any()
                    }
                }}

                <nav class="flex items-center gap-1.5 min-w-0 text-xs" aria-label="章节位置">
                    <span class="hidden md:inline max-w-24 lg:max-w-36 truncate text-[var(--text-muted)]" title=volume_title>
                        {volume_title}
                    </span>
                    <span class="hidden md:inline text-[var(--text-muted)]" aria-hidden="true">"/"</span>
                    <span class="truncate font-semibold text-[var(--text-primary)]" title=chapter_title>
                        {chapter_title}
                    </span>
                </nav>

                <div class="flex items-center gap-0.5 shrink-0 ml-auto md:ml-1" role="group" aria-label="章节切换">
                    <button
                        type="button"
                        class="h-8 px-2 rounded-md text-xs text-[var(--text-secondary)] hover:bg-[var(--surface-subtle)] hover:text-[var(--text-primary)] transition-colors cursor-pointer"
                        aria-label="上一章"
                        title="上一章"
                        on:click=on_prev_chapter
                    >
                        <span aria-hidden="true">"‹ "</span>"上一章"
                    </button>
                    <button
                        type="button"
                        class="h-8 px-2 rounded-md text-xs text-[var(--text-secondary)] hover:bg-[var(--surface-subtle)] hover:text-[var(--text-primary)] transition-colors cursor-pointer"
                        aria-label="下一章"
                        title="下一章"
                        on:click=on_next_chapter
                    >
                        "下一章"<span aria-hidden="true">" ›"</span>
                    </button>
                </div>
            </div>

            <div class="flex items-center gap-1 md:gap-2 shrink-0" role="group" aria-label="章节操作">
                <button
                    type="button"
                    class="h-8 px-2 rounded-md text-xs font-medium text-[var(--text-secondary)] hover:bg-[var(--surface-subtle)] hover:text-[var(--text-primary)] transition-colors cursor-pointer"
                    aria-label="历史版本"
                    title="查看章节版本历史与时间轴回滚"
                    on:click=move |_| {
                        if app_ctx.current_chapter.get().is_some() {
                            app_ctx.is_revisions_modal_open.set(true);
                        }
                    }
                >
                    <span class="hidden sm:inline">"历史版本"</span>
                    <span class="sm:hidden" aria-hidden="true">"🕒"</span>
                </button>

                <button
                    type="button"
                    class="h-8 px-2 rounded-md bg-[var(--accent-soft)] text-[var(--accent-color)] hover:bg-[var(--accent-color)] hover:text-[var(--text-inverse)] text-xs font-semibold flex items-center gap-1.5 transition-colors cursor-pointer"
                    aria-label="提炼本章"
                    title="从当前正文提炼世界观、角色、剧情和大纲"
                    on:click=on_click_extract
                >
                    <span class="hidden sm:inline">"提炼本章"</span>
                    <span class="sm:hidden" aria-hidden="true">"✨"</span>
                    {move || {
                        let count = cand_count();
                        if count > 0 {
                            view! {
                                <span class="min-w-4 px-1 text-[10px] rounded-full font-bold">
                                    {count}
                                </span>
                            }.into_any()
                        } else {
                            view! { <span class="hidden"></span> }.into_any()
                        }
                    }}
                </button>

                <div
                    class=move || {
                        if !app_ctx.right_panel_open.get() {
                            "relative flex items-center"
                        } else {
                            "hidden"
                        }
                    }
                >
                    <button
                        type="button"
                        class="h-8 px-2 rounded-md text-xs font-medium text-[var(--text-secondary)] hover:bg-[var(--surface-subtle)] transition-colors cursor-pointer"
                        aria-label="更多章节操作"
                        aria-expanded=move || more_open.get()
                        title="更多"
                        on:click=move |_| more_open.update(|value| *value = !*value)
                    >
                        "更多"
                    </button>
                    <div
                        class=move || {
                            if more_open.get() {
                                "absolute right-0 top-full mt-1 py-1 w-40 surface-raised border border-[var(--border-color)] rounded-lg shadow-lg z-30"
                            } else {
                                "hidden"
                            }
                        }
                    >
                        <button
                            type="button"
                            class="w-full px-3 py-2 text-left text-xs text-[var(--text-secondary)] hover:bg-[var(--surface-subtle)] cursor-pointer"
                            on:click=move |_| {
                                crate::components::structure_panel::save_button::perform_save(app_ctx);
                                more_open.set(false);
                            }
                        >
                            {move || {
                                if app_ctx.save_status.get().is_dirty() {
                                    "保存修改 *"
                                } else {
                                    "已保存"
                                }
                            }}
                        </button>
                        <button
                            type="button"
                            class="w-full px-3 py-2 text-left text-xs text-[var(--text-secondary)] hover:bg-[var(--surface-subtle)] cursor-pointer"
                            on:click=move |_| {
                                app_ctx.right_panel_open.set(true);
                                more_open.set(false);
                            }
                        >
                            "展开结构目录"
                        </button>
                    </div>
                </div>
            </div>
        </div>
    }
}
