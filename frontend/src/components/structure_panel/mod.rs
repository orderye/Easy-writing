pub mod chapter_list;
pub mod save_button;
pub mod volume_list;

use crate::components::ai::polish_button::PolishButton;
use crate::components::layout::panel_toggle::RightToggle;
use crate::components::structure_panel::save_button::SaveButton;
use crate::components::structure_panel::volume_list::VolumeList;
use crate::state::AppContext;
use crate::tauri_api::invoke_cmd;
use leptos::prelude::*;

const FOCUS: &str = "focus:outline-none focus-visible:ring-2 focus-visible:ring-[var(--accent-color)] focus-visible:ring-offset-1 focus-visible:ring-offset-[var(--surface-panel)]";
const FIELD: &str = "min-w-0 rounded-md border border-[var(--border-color)] bg-[var(--surface-raised)] text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:outline-none focus-visible:ring-2 focus-visible:ring-[var(--accent-color)]";

#[component]
pub fn StructurePanel(app_ctx: AppContext) -> impl IntoView {
    let current_chapter_summary = RwSignal::new(String::new());
    let current_chapter_status = RwSignal::new("draft".to_string());
    let current_pov_id = RwSignal::new(String::new());
    let current_story_time = RwSignal::new(String::new());
    let pov_candidates = RwSignal::new(Vec::<shared_types::Character>::new());
    let inspector_open = RwSignal::new(false);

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

    Effect::new(move |_| {
        let s = current_chapter_summary.get();
        let st = current_chapter_status.get();
        save_chapter_meta(s, st);
    });

    view! {
        <aside
            aria-label="作品结构"
            data-open=move || (app_ctx.right_panel_open.get() && !app_ctx.is_focus_mode.get()).to_string()
            class=move || {
                format!(
                    "h-full surface-panel border-l border-[var(--border-color)] flex flex-col panel-transition select-none shrink-0 {}",
                    if app_ctx.right_panel_open.get() && !app_ctx.is_focus_mode.get() { "w-72" } else { "w-0 overflow-hidden border-none" }
                )
            }
        >
            <div class="h-11 min-h-11 border-b border-[var(--border-color)] px-3 flex items-center justify-between shrink-0">
                <span class="font-bold text-[var(--text-primary)] text-sm">"作品结构"</span>
                <div class="flex items-center gap-1">
                    <SaveButton app_ctx=app_ctx />
                    <RightToggle is_open=app_ctx.right_panel_open />
                </div>
            </div>

            <div class="px-3 py-2 border-b border-[var(--border-color)] shrink-0 space-y-1.5">
                <div class="relative flex items-center">
                    <span class="absolute left-2 text-[var(--text-muted)] pointer-events-none" aria-hidden="true">"⌕"</span>
                    <input
                        type="search"
                        aria-label="搜索章节标题"
                        class=format!("w-full h-7 text-xs pl-6 pr-7 py-1 {} {}", FIELD, FOCUS)
                        placeholder="搜索章节标题..."
                        prop:value=move || app_ctx.chapter_search_query.get()
                        on:input=move |ev| app_ctx.chapter_search_query.set(event_target_value(&ev))
                    />
                    {move || {
                        if !app_ctx.chapter_search_query.get().is_empty() {
                            view! {
                                <button
                                    type="button"
                                    aria-label="清空搜索"
                                    class=format!("absolute right-1 w-6 h-6 rounded text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:bg-[var(--surface-subtle)] cursor-pointer {}", FOCUS)
                                    on:click=move |_| app_ctx.chapter_search_query.set(String::new())
                                >
                                    "×"
                                </button>
                            }.into_any()
                        } else {
                            view! { <span class="hidden"></span> }.into_any()
                        }
                    }}
                </div>

                <div role="group" aria-label="按章节状态筛选" class="grid grid-cols-4 gap-0.5 rounded-md bg-[var(--surface-subtle)] p-0.5 text-[11px]">
                    {[
                        ("all", "全部"),
                        ("draft", "草稿"),
                        ("editing", "修改中"),
                        ("finalized", "定稿"),
                    ].into_iter().map(|(val, label)| {
                        let v_str = val.to_string();
                        let is_selected = move || app_ctx.chapter_status_filter.get() == val;
                        view! {
                            <button
                                type="button"
                                aria-label=format!("筛选状态：{}", label)
                                aria-pressed=move || is_selected()
                                class=move || {
                                    if is_selected() {
                                        format!("py-1 rounded font-medium bg-[var(--accent-color)] text-[var(--text-inverse)] cursor-pointer {}", FOCUS)
                                    } else {
                                        format!("py-1 rounded text-[var(--text-secondary)] hover:bg-[var(--surface-raised)] hover:text-[var(--text-primary)] cursor-pointer {}", FOCUS)
                                    }
                                }
                                on:click=move |_| app_ctx.chapter_status_filter.set(v_str.clone())
                            >
                                {label}
                            </button>
                        }
                    }).collect::<Vec<_>>()}
                </div>

                <div class="grid grid-cols-2 gap-1.5">
                    <select
                        aria-label="按视角角色筛选章节"
                        class=format!("h-7 text-[11px] px-1 cursor-pointer truncate {} {}", FIELD, FOCUS)
                        prop:value=move || app_ctx.chapter_pov_filter.get()
                        on:change=move |ev| app_ctx.chapter_pov_filter.set(event_target_value(&ev))
                    >
                        <option value="">"视角：全部"</option>
                        {move || {
                            pov_candidates.get().into_iter().map(|c| {
                                view! { <option value={c.id.clone()}>{c.name.clone()}</option> }
                            }).collect::<Vec<_>>()
                        }}
                    </select>
                    <input
                        type="search"
                        aria-label="按故事时间筛选章节"
                        class=format!("h-7 text-[11px] px-1.5 py-1 {} {}", FIELD, FOCUS)
                        placeholder="故事时间..."
                        prop:value=move || app_ctx.chapter_story_time_filter.get()
                        on:input=move |ev| app_ctx.chapter_story_time_filter.set(event_target_value(&ev))
                    />
                </div>
            </div>

            <VolumeList app_ctx=app_ctx />

            {move || {
                if let Some(ch) = app_ctx.current_chapter.get() {
                    let title = ch.title.clone();
                    view! {
                        <section class="border-t border-[var(--border-color)] shrink-0" aria-label="当前章检查器">
                            <h2>
                                <button
                                    type="button"
                                    aria-expanded=move || inspector_open.get()
                                    aria-controls="current-chapter-inspector"
                                    class=format!("w-full h-9 px-3 flex items-center justify-between gap-2 text-xs text-[var(--text-secondary)] hover:bg-[var(--surface-subtle)] cursor-pointer {}", FOCUS)
                                    on:click=move |_| inspector_open.update(|v| *v = !*v)
                                >
                                    <span class="min-w-0 truncate font-medium text-[var(--text-primary)]">{title.clone()}</span>
                                    <span class="flex items-center gap-1 shrink-0">
                                        <span class="text-[10px] text-[var(--text-muted)]">"章节信息"</span>
                                        <span class=move || if inspector_open.get() { "rotate-180" } else { "" } aria-hidden="true">"▾"</span>
                                    </span>
                                </button>
                            </h2>
                            <div
                                id="current-chapter-inspector"
                                hidden=move || !inspector_open.get()
                                class="px-3 pb-3 space-y-2"
                            >
                                <select
                                    aria-label="当前章状态"
                                    class=format!("h-7 w-full text-[11px] px-1.5 font-medium cursor-pointer {} {}", FIELD, FOCUS)
                                    prop:value=move || current_chapter_status.get()
                                    on:change=move |ev| current_chapter_status.set(event_target_value(&ev))
                                >
                                    <option value="draft">"草稿"</option>
                                    <option value="editing">"修改中"</option>
                                    <option value="finalized">"已定稿"</option>
                                </select>
                                <div class="space-y-1">
                                    <div class="flex items-center justify-between gap-2">
                                        <span class="text-[10px] text-[var(--text-muted)] font-medium">"本章梗概摘要（同步章纲）"</span>
                                        <PolishButton module_key="chapter_summary" content=current_chapter_summary on_adopt=Callback::new(move |text| current_chapter_summary.set(text)) label="修饰" />
                                    </div>
                                    <textarea
                                        aria-label="本章梗概摘要"
                                        class=format!("w-full min-h-16 resize-y text-xs p-1.5 {} {}", FIELD, FOCUS)
                                        placeholder="输入单章核心摘要..."
                                        prop:value=move || current_chapter_summary.get()
                                        on:input=move |ev| current_chapter_summary.set(event_target_value(&ev))
                                    ></textarea>
                                </div>
                                <div class="grid grid-cols-2 gap-1.5">
                                    <select
                                        aria-label="本章视角角色"
                                        class=format!("h-7 text-[11px] px-1 cursor-pointer truncate {} {}", FIELD, FOCUS)
                                        prop:value=move || current_pov_id.get()
                                        on:change=move |ev| save_chapter_pov(event_target_value(&ev), current_story_time.get_untracked())
                                    >
                                        <option value="">"视角：未指定"</option>
                                        {move || {
                                            pov_candidates.get().into_iter().map(|c| {
                                                view! { <option value={c.id.clone()}>{c.name.clone()}</option> }
                                            }).collect::<Vec<_>>()
                                        }}
                                    </select>
                                    <input
                                        type="text"
                                        aria-label="本章故事时间"
                                        class=format!("h-7 text-[11px] px-1.5 py-1 {} {}", FIELD, FOCUS)
                                        placeholder="故事时间..."
                                        prop:value=move || current_story_time.get()
                                        on:change=move |ev| save_chapter_pov(current_pov_id.get_untracked(), event_target_value(&ev))
                                    />
                                </div>
                            </div>
                        </section>
                    }.into_any()
                } else {
                    view! { <div class="hidden"></div> }.into_any()
                }
            }}
        </aside>
    }
}
