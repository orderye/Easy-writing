use crate::components::icons::{
    IconChevronLeft, IconChevronRight, IconHistory, IconMaximize, IconSave, IconSearch,
    IconSliders, IconSparkles, IconZap,
};
use crate::components::structure_panel::save_button::perform_save;
use crate::state::AppContext;
use crate::tauri_api::invoke_cmd;
use leptos::prelude::*;

#[component]
pub fn FolioInspector(app_ctx: AppContext) -> impl IntoView {
    let active_tab = move || app_ctx.inspector_tab.get();
    let current_chapter_summary = RwSignal::new(String::new());
    let current_chapter_status = RwSignal::new("draft".to_string());
    let current_pov_id = RwSignal::new(String::new());
    let current_story_time = RwSignal::new(String::new());
    let pov_candidates = RwSignal::new(Vec::<shared_types::Character>::new());

    Effect::new(move |_| {
        if let Some(ch) = app_ctx.current_chapter.get() {
            current_chapter_summary.set(ch.summary);
            current_chapter_status.set(ch.status);
            current_pov_id.set(ch.pov_character_id.clone().unwrap_or_default());
            current_story_time.set(ch.story_time.clone().unwrap_or_default());
        }
    });

    Effect::new(move |_| {
        let novel_id = app_ctx.current_novel.get().map(|n| n.id);
        leptos::task::spawn_local(async move {
            if let Some(nid) = novel_id {
                if let Ok(list) = invoke_cmd("list_characters")
                    .arg("novel_id", nid)
                    .send::<Vec<shared_types::Character>>()
                    .await
                {
                    pov_candidates.set(list);
                }
            }
        });
    });

    let save_chapter_meta = move |new_summary: String, new_status: String| {
        if let Some(mut ch) = app_ctx.current_chapter.get() {
            if ch.summary != new_summary || ch.status != new_status {
                ch.summary = new_summary.clone();
                ch.status = new_status.clone();
                app_ctx.current_chapter.set(Some(ch.clone()));

                let mut map = app_ctx.chapters_map.get();
                if let Some(item) = map.iter_mut().find(|h| h.id == ch.id) {
                    item.summary = new_summary.clone();
                    item.status = new_status.clone();
                }
                app_ctx.chapters_map.set(map);

                let cid = ch.id;
                let ctitle = ch.title;
                leptos::task::spawn_local(async move {
                    let _ = invoke_cmd("update_chapter_meta")
                        .arg("id", cid)
                        .arg("title", ctitle)
                        .arg("summary", new_summary)
                        .arg("status", new_status)
                        .send_unit()
                        .await;
                });
            }
        }
    };

    let save_chapter_pov = move |pov: String, story_time: String| {
        let Some(mut ch) = app_ctx.current_chapter.get() else {
            return;
        };
        let pov_opt = if pov.is_empty() {
            None
        } else {
            Some(pov.clone())
        };
        let time_opt = if story_time.trim().is_empty() {
            None
        } else {
            Some(story_time.trim().to_string())
        };
        if ch.pov_character_id == pov_opt && ch.story_time == time_opt {
            return;
        }
        ch.pov_character_id = pov_opt.clone();
        ch.story_time = time_opt.clone();
        app_ctx.current_chapter.set(Some(ch.clone()));

        let mut map = app_ctx.chapters_map.get();
        if let Some(item) = map.iter_mut().find(|h| h.id == ch.id) {
            item.pov_character_id = pov_opt.clone();
            item.story_time = time_opt.clone();
        }
        app_ctx.chapters_map.set(map);

        let cid = ch.id;
        leptos::task::spawn_local(async move {
            let _ = invoke_cmd("update_chapter_pov")
                .arg("id", cid)
                .opt("pov_character_id", pov_opt)
                .opt("story_time", time_opt)
                .send_unit()
                .await;
        });
    };

    let on_trigger_extract = move |_| {
        let count = app_ctx.extraction_candidates.get().len();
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

    let cand_count = move || app_ctx.extraction_candidates.get().len();

    view! {
        <aside
            aria-label="写作检查器"
            class=move || {
                if app_ctx.right_panel_open.get()
                    && !app_ctx.is_focus_mode.get()
                    && app_ctx.active_view.get() == "write"
                {
                    "folio-inspector h-full w-[312px] xl:w-[344px] shrink-0 flex flex-col overflow-hidden select-none"
                } else {
                    "folio-inspector h-full w-0 shrink-0 overflow-hidden border-none pointer-events-none"
                }
            }
        >
            // Segmented control: 润色 | 提炼 | 笔记 (Refine | Hooks | Notes)
            <div class="shrink-0 px-4 pt-3.5 pb-3 border-b border-[var(--border-color)] flex items-center justify-center">
                <nav class="folio-seg w-full grid grid-cols-3" role="tablist" aria-label="检查器标签">
                    <button
                        type="button"
                        role="tab"
                        class="folio-seg-item w-full"
                        aria-selected=move || (active_tab() == "refine").to_string()
                        data-active=move || (active_tab() == "refine").to_string()
                        on:click=move |_| app_ctx.inspector_tab.set("refine".to_string())
                    >
                        "润色"
                    </button>
                    <button
                        type="button"
                        role="tab"
                        class="folio-seg-item w-full"
                        aria-selected=move || (active_tab() == "extract").to_string()
                        data-active=move || (active_tab() == "extract").to_string()
                        on:click=move |_| app_ctx.inspector_tab.set("extract".to_string())
                    >
                        <span>"提炼"</span>
                        {move || {
                            let c = cand_count();
                            if c > 0 {
                                view! {
                                    <span class="px-1.5 py-0.2 rounded-full bg-[var(--folio-amber-bg)] text-[var(--folio-amber-fg)] text-[10px] font-semibold">
                                        {c}
                                    </span>
                                }.into_any()
                            } else {
                                view! { <span></span> }.into_any()
                            }
                        }}
                    </button>
                    <button
                        type="button"
                        role="tab"
                        class="folio-seg-item w-full"
                        aria-selected=move || (active_tab() == "notes").to_string()
                        data-active=move || (active_tab() == "notes").to_string()
                        on:click=move |_| app_ctx.inspector_tab.set("notes".to_string())
                    >
                        "笔记"
                    </button>
                </nav>
            </div>

            // Tab body
            <div class="flex-1 min-h-0 overflow-y-auto px-4 py-4 space-y-3">
                {move || match active_tab().as_str() {
                    "extract" => view! {
                        <div class="space-y-3">
                            <div class="flex items-center justify-between">
                                <span class="folio-section-label">"AI 设定提炼候选"</span>
                                <button
                                    type="button"
                                    class="text-[11px] font-medium text-[var(--folio-amber-fg)] hover:opacity-80 cursor-pointer"
                                    on:click=on_trigger_extract
                                >
                                    {move || if cand_count() > 0 { "打开审核" } else { "立即提炼" }}
                                </button>
                            </div>

                            {move || {
                                let cands = app_ctx.extraction_candidates.get();
                                if cands.is_empty() {
                                    view! {
                                        <button
                                            type="button"
                                            class="folio-action-card"
                                            on:click=on_trigger_extract
                                        >
                                            <div class="folio-action-icon">
                                                <IconSparkles class="w-3.5 h-3.5" />
                                            </div>
                                            <div class="min-w-0">
                                                <div class="text-[12px] font-semibold text-[var(--text-primary)]">"从当前章节提炼设定"</div>
                                                <div class="text-[11px] text-[var(--text-muted)] mt-0.5 leading-relaxed">
                                                    "自动识别正文中的角色、世界观设定、剧情线与章纲要点"
                                                </div>
                                            </div>
                                        </button>
                                    }.into_any()
                                } else {
                                    cands.into_iter().take(6).map(|cand| {
                                        let kind_label = match cand.kind.as_str() {
                                            "character" => "角色",
                                            "worldview" => "设定",
                                            "plot" => "剧情",
                                            "chapter_summary" | "outline" => "大纲",
                                            _ => "条目",
                                        };
                                        let title = cand.title.clone();
                                        let preview = if cand.evidence.trim().is_empty() {
                                            cand.payload.clone()
                                        } else {
                                            cand.evidence.clone()
                                        };
                                        view! {
                                            <button
                                                type="button"
                                                class="folio-action-card flex-col gap-1.5"
                                                on:click=move |_| app_ctx.is_extract_modal_open.set(true)
                                            >
                                                <span class="folio-amber-chip h-5 px-2 text-[10px]" data-active="true">{kind_label}</span>
                                                <div class="text-[12px] font-semibold text-[var(--text-primary)] leading-snug">{title}</div>
                                                <div class="text-[11px] text-[var(--text-muted)] line-clamp-2 leading-relaxed">{preview}</div>
                                            </button>
                                        }
                                    }).collect::<Vec<_>>().into_any()
                                }
                            }}
                        </div>
                    }.into_any(),
                    "notes" => view! {
                        <div class="space-y-4">
                            <div class="space-y-2">
                                <span class="folio-section-label">"本章梗概"</span>
                                <textarea
                                    aria-label="本章梗概摘要"
                                    class="w-full min-h-[120px] resize-y rounded-xl border border-[var(--border-color)] bg-[var(--folio-card-bg)] p-3 text-xs leading-relaxed text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:outline-none focus:border-[var(--accent-color)]"
                                    placeholder="记下这一章的核心冲突、转折或灵感草稿..."
                                    prop:value=move || current_chapter_summary.get()
                                    on:input=move |ev| {
                                        let val = event_target_value(&ev);
                                        current_chapter_summary.set(val.clone());
                                        save_chapter_meta(val, current_chapter_status.get_untracked());
                                    }
                                ></textarea>
                            </div>

                            <div class="space-y-2">
                                <span class="folio-section-label">"章节元信息"</span>
                                <div class="space-y-2 rounded-xl border border-[var(--border-color)] bg-[var(--folio-card-bg)] p-3">
                                    <label class="block space-y-1">
                                        <span class="text-[11px] text-[var(--text-muted)]">"写作状态"</span>
                                        <select
                                            aria-label="检查器章节状态"
                                            class="w-full h-8 rounded-lg border border-[var(--border-color)] bg-[var(--surface-raised)] px-2.5 text-xs text-[var(--text-primary)] focus:outline-none focus:border-[var(--accent-color)] cursor-pointer"
                                            prop:value=move || current_chapter_status.get()
                                            on:change=move |ev| {
                                                let val = event_target_value(&ev);
                                                current_chapter_status.set(val.clone());
                                                save_chapter_meta(current_chapter_summary.get_untracked(), val);
                                            }
                                        >
                                            <option value="draft">"草稿"</option>
                                            <option value="editing">"修改中"</option>
                                            <option value="finalized">"已定稿"</option>
                                        </select>
                                    </label>

                                    <label class="block space-y-1">
                                        <span class="text-[11px] text-[var(--text-muted)]">"视角角色 (POV)"</span>
                                        <select
                                            aria-label="检查器视角角色"
                                            class="w-full h-8 rounded-lg border border-[var(--border-color)] bg-[var(--surface-raised)] px-2.5 text-xs text-[var(--text-primary)] focus:outline-none focus:border-[var(--accent-color)] cursor-pointer"
                                            prop:value=move || current_pov_id.get()
                                            on:change=move |ev| {
                                                let val = event_target_value(&ev);
                                                current_pov_id.set(val.clone());
                                                save_chapter_pov(val, current_story_time.get_untracked());
                                            }
                                        >
                                            <option value="">"未指定"</option>
                                            {move || {
                                                pov_candidates.get().into_iter().map(|c| {
                                                    view! { <option value={c.id.clone()}>{c.name.clone()}</option> }
                                                }).collect::<Vec<_>>()
                                            }}
                                        </select>
                                    </label>

                                    <label class="block space-y-1">
                                        <span class="text-[11px] text-[var(--text-muted)]">"故事时间"</span>
                                        <input
                                            type="text"
                                            aria-label="检查器故事时间"
                                            class="w-full h-8 rounded-lg border border-[var(--border-color)] bg-[var(--surface-raised)] px-2.5 text-xs text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:outline-none focus:border-[var(--accent-color)]"
                                            placeholder="例如：第三年秋 · 雨夜"
                                            prop:value=move || current_story_time.get()
                                            on:change=move |ev| {
                                                let val = event_target_value(&ev);
                                                current_story_time.set(val.clone());
                                                save_chapter_pov(current_pov_id.get_untracked(), val);
                                            }
                                        />
                                    </label>
                                </div>
                            </div>
                        </div>
                    }.into_any(),
                    _ => view! {
                        <div class="space-y-2.5">
                            <span class="folio-section-label block mb-2">"写作与审校工具"</span>

                            <button type="button" class="folio-action-card" on:click=on_trigger_extract>
                                <div class="folio-action-icon">
                                    <IconSparkles class="w-3.5 h-3.5" />
                                </div>
                                <div class="min-w-0">
                                    <div class="text-[12px] font-semibold text-[var(--text-primary)]">"AI 章节提炼"</div>
                                    <div class="text-[11px] text-[var(--text-muted)] mt-0.5">"识别角色、设定、伏笔与剧情线"</div>
                                </div>
                            </button>

                            <button
                                type="button"
                                class="folio-action-card"
                                on:click=move |_| {
                                    if app_ctx.current_chapter.get().is_some() {
                                        app_ctx.is_revisions_modal_open.set(true);
                                    }
                                }
                            >
                                <div class="folio-action-icon">
                                    <IconHistory class="w-3.5 h-3.5" />
                                </div>
                                <div class="min-w-0">
                                    <div class="text-[12px] font-semibold text-[var(--text-primary)]">"历史版本回滚"</div>
                                    <div class="text-[11px] text-[var(--text-muted)] mt-0.5">"对比时间轴快照并安全恢复正文"</div>
                                </div>
                            </button>

                            <button
                                type="button"
                                class="folio-action-card"
                                on:click=move |_| app_ctx.is_search_open.set(true)
                            >
                                <div class="folio-action-icon">
                                    <IconSearch class="w-3.5 h-3.5" />
                                </div>
                                <div class="min-w-0">
                                    <div class="text-[12px] font-semibold text-[var(--text-primary)]">"全书搜索替换"</div>
                                    <div class="text-[11px] text-[var(--text-muted)] mt-0.5">"跨卷章精准查找与批量替换 (⌘F)"</div>
                                </div>
                            </button>

                            <button
                                type="button"
                                class="folio-action-card"
                                on:click=move |_| app_ctx.is_spotlight_mode.update(|v| *v = !*v)
                            >
                                <div class="folio-action-icon">
                                    <IconZap class="w-3.5 h-3.5" />
                                </div>
                                <div class="min-w-0 flex-1">
                                    <div class="flex items-center justify-between gap-2">
                                        <span class="text-[12px] font-semibold text-[var(--text-primary)]">"聚光灯聚焦"</span>
                                        <span class="text-[10px] text-[var(--folio-amber-fg)]">
                                            {move || if app_ctx.is_spotlight_mode.get() { "已开启" } else { "关闭" }}
                                        </span>
                                    </div>
                                    <div class="text-[11px] text-[var(--text-muted)] mt-0.5">"淡化非当前段落，安静沉浸写作"</div>
                                </div>
                            </button>

                            <button
                                type="button"
                                class="folio-action-card"
                                on:click=move |_| app_ctx.is_typewriter_mode.update(|v| *v = !*v)
                            >
                                <div class="folio-action-icon">
                                    <IconSliders class="w-3.5 h-3.5" />
                                </div>
                                <div class="min-w-0 flex-1">
                                    <div class="flex items-center justify-between gap-2">
                                        <span class="text-[12px] font-semibold text-[var(--text-primary)]">"打字机居中"</span>
                                        <span class="text-[10px] text-[var(--folio-amber-fg)]">
                                            {move || if app_ctx.is_typewriter_mode.get() { "已开启" } else { "关闭" }}
                                        </span>
                                    </div>
                                    <div class="text-[11px] text-[var(--text-muted)] mt-0.5">"保持光标行垂直居中 (⌘⇧T)"</div>
                                </div>
                            </button>

                            <button
                                type="button"
                                class="folio-action-card"
                                on:click=move |_| app_ctx.is_focus_mode.update(|v| *v = !*v)
                            >
                                <div class="folio-action-icon">
                                    <IconMaximize class="w-3.5 h-3.5" />
                                </div>
                                <div class="min-w-0">
                                    <div class="text-[12px] font-semibold text-[var(--text-primary)]">"全屏专注模式"</div>
                                    <div class="text-[11px] text-[var(--text-muted)] mt-0.5">"隐藏边框与侧栏，独享写作空间 (⌘⇧F)"</div>
                                </div>
                            </button>

                            <div class="pt-3 border-t border-[var(--border-color)] flex items-center gap-2">
                                <button
                                    type="button"
                                    class="folio-pill-btn flex-1"
                                    title="上一章"
                                    on:click=on_prev_chapter
                                >
                                    <IconChevronLeft class="w-3.5 h-3.5" />
                                    <span>"上一章"</span>
                                </button>
                                <button
                                    type="button"
                                    class="folio-pill-btn flex-1"
                                    title="下一章"
                                    on:click=on_next_chapter
                                >
                                    <span>"下一章"</span>
                                    <IconChevronRight class="w-3.5 h-3.5" />
                                </button>
                                <button
                                    type="button"
                                    class="folio-icon-btn shrink-0"
                                    title="立即保存 (⌘S)"
                                    aria-label="立即保存当前章节"
                                    on:click=move |_| perform_save(app_ctx)
                                >
                                    <IconSave class="w-3.5 h-3.5" />
                                </button>
                            </div>
                        </div>
                    }.into_any(),
                }}
            </div>
        </aside>
    }
}
