use crate::components::ai::polish_button::PolishButton;
use crate::state::AppContext;
use crate::tauri_api::invoke_cmd;
use leptos::prelude::*;


const FOCUS: &str = "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--focus-ring)]";

#[component]
pub fn OutlineView(app_ctx: AppContext) -> impl IntoView {
    let synopsis = RwSignal::new(
        app_ctx
            .current_novel
            .get()
            .map(|n| n.synopsis)
            .unwrap_or_default(),
    );

    // Sync when novel changes
    Effect::new(move |_| {
        if let Some(n) = app_ctx.current_novel.get() {
            synopsis.set(n.synopsis);
        }
    });

    // Save novel synopsis on change
    Effect::new(move |_| {
        let val = synopsis.get();
        if let Some(mut novel) = app_ctx.current_novel.get() {
            if novel.synopsis != val {
                novel.synopsis = val.clone();
                app_ctx.current_novel.set(Some(novel.clone()));
                leptos::task::spawn_local(async move {
                    let _ = invoke_cmd("update_novel")
                        .arg("id", novel.id)
                        .arg("title", novel.title)
                        .arg("synopsis", val)
                        .send_unit()
                        .await;
                });
            }
        }
    });

    let volumes = move || app_ctx.volumes_list.get();

    let on_jump_to_chapter = move |chapter_id: String| {
        // 与章节列表共用同一条切章通道：它会检查未保存修改、
        // 在读取期间锁定编辑器、并在失败/竞态时给出提示。
        // 旧实现自己 get_chapter + set_content，绕过了所有保护，
        // 还会在读取失败时静默留在旧章节。
        if let Some(header) = app_ctx
            .chapters_map
            .get_untracked()
            .into_iter()
            .find(|h| h.id == chapter_id)
        {
            crate::components::structure_panel::chapter_list::request_switch_chapter(
                app_ctx, header,
            );
        } else {
            app_ctx
                .save_alert
                .set(Some("该章节不在当前作品的章节列表中".to_string()));
        }
    };

    view! {
        <div class="flex-1 min-h-0 overflow-y-auto p-3 space-y-4">
            // Layer 1: Whole novel synopsis
            <div>
                <div class="flex items-center justify-between mb-1.5">
                    <h2 class="text-xs font-semibold uppercase tracking-wider text-[var(--text-secondary)]">"全篇梗概（总纲）"</h2>
                    <PolishButton module_key="outline" content=synopsis on_adopt=Callback::new(move |text| synopsis.set(text)) />
                </div>
                <textarea
                    class=format!("min-h-[70px] w-full rounded-md border border-[var(--border-color)] bg-[var(--surface-raised)] p-2 text-xs leading-relaxed text-[var(--text-secondary)] placeholder:text-[var(--text-muted)] {FOCUS}")
                    aria-label="全篇梗概"
                    placeholder="输入小说的核心主线、主要悬念与高潮走向……"
                    prop:value=move || synopsis.get()
                    on:input=move |ev| synopsis.set(event_target_value(&ev))
                ></textarea>
            </div>

            // Layer 2 & 3: Volumes (卷纲) & Chapters (章纲)
            <div class="space-y-3">
                <h2 class="text-xs font-semibold uppercase tracking-wider text-[var(--text-secondary)]">"卷纲与章纲列表"</h2>
                <For
                    each=volumes
                    key=|v| v.id.clone()
                    children=move |vol| {
                        let vol_id = vol.id.clone();
                        let vid_for_title = vol_id.clone();
                        let volume_title = move || {
                            app_ctx
                                .volumes_list
                                .get()
                                .into_iter()
                                .find(|v| v.id == vid_for_title)
                                .map(|v| v.title)
                                .unwrap_or_default()
                        };

                        let vol_id_for_chs = vol_id.clone();
                        let chs = move || {
                            let vid = vol_id_for_chs.clone();
                            app_ctx
                                .chapters_map
                                .get()
                                .into_iter()
                                .filter(|c| c.volume_id == vid)
                                .collect::<Vec<_>>()
                        };

                        // 直接读中央 volumes_list，不再为每一卷维护本地副本。
                        // 否则 Structure 改了卷纲，当前 `For` 子项不会重建，永远显示旧值。
                        let vid_for_value = vol_id.clone();
                        let summary_value = move || {
                            app_ctx
                                .volumes_list
                                .get()
                                .into_iter()
                                .find(|v| v.id == vid_for_value)
                                .map(|v| v.summary)
                                .unwrap_or_default()
                        };
                        let vid_for_polish = vol_id.clone();
                        let polish_content = Signal::derive(move || {
                            app_ctx
                                .volumes_list
                                .get()
                                .into_iter()
                                .find(|v| v.id == vid_for_polish)
                                .map(|v| v.summary)
                                .unwrap_or_default()
                        });

                        let vid_for_input = vol_id.clone();
                        let apply_summary = Callback::new(move |new_val: String| {
                            let mut list = app_ctx.volumes_list.get();
                            let title = list
                                .iter()
                                .find(|v| v.id == vid_for_input)
                                .map(|v| v.title.clone())
                                .unwrap_or_default();
                            if let Some(v) = list.iter_mut().find(|v| v.id == vid_for_input) {
                                v.summary = new_val.clone();
                            }
                            app_ctx.volumes_list.set(list);
                            let vid = vid_for_input.clone();
                            leptos::task::spawn_local(async move {
                                let _ = invoke_cmd("update_volume")
                                    .arg("id", vid)
                                    .arg("title", title)
                                    .arg("summary", new_val)
                                    .send_unit()
                                    .await;
                            });
                        });
                        let on_summary_input = move |ev| {
                            apply_summary.run(event_target_value(&ev));
                        };

                        view! {
                            <div class="space-y-2 rounded-lg border border-[var(--border-color)] bg-[var(--surface-raised)] p-2.5 shadow-2xs">
                                <div class="flex items-center justify-between gap-2">
                                    <h3 class="truncate text-xs font-bold text-[var(--text-primary)]">{volume_title}</h3>
                                    <PolishButton module_key="volume_summary" content=polish_content on_adopt=apply_summary label="修饰卷纲" />
                                </div>
                                <textarea
                                    class=format!("min-h-[45px] w-full rounded-md border border-[var(--border-color)] bg-[var(--surface-subtle)] p-2 text-xs leading-relaxed text-[var(--text-secondary)] placeholder:text-[var(--text-muted)] {FOCUS}")
                                    aria-label="卷纲摘要"
                                    placeholder="提炼本卷主题与走向（卷纲）..."
                                    prop:value=summary_value
                                    on:input=on_summary_input
                                ></textarea>

                                // Chapters under this volume
                                <div class="space-y-2 border-l-2 border-[var(--border-color)] pl-2 pt-1">
                                    <For
                                        each=chs
                                        key=|c| c.id.clone()
                                        children=move |ch| {
                                            let ch_id = ch.id.clone();
                                            let ch_id_for_jump = ch_id.clone();

                                            // 章纲也直接读中央 chapters_map；标题/字数一并
                                            // 动态读取，Structure 修改后这里立即同步。
                                            let cid_title = ch_id.clone();
                                            let chapter_title = move || {
                                                app_ctx
                                                    .chapters_map
                                                    .get()
                                                    .into_iter()
                                                    .find(|c| c.id == cid_title)
                                                    .map(|c| c.title)
                                                    .unwrap_or_default()
                                            };
                                            let chapter_title_text = chapter_title.clone();
                                            let chapter_title_aria = chapter_title.clone();
                                            let cid_words = ch_id.clone();
                                            let chapter_words = move || {
                                                app_ctx
                                                    .chapters_map
                                                    .get()
                                                    .into_iter()
                                                    .find(|c| c.id == cid_words)
                                                    .map(|c| c.word_count)
                                                    .unwrap_or(0)
                                            };
                                            let cid_value = ch_id.clone();
                                            let summary_value = move || {
                                                app_ctx
                                                    .chapters_map
                                                    .get()
                                                    .into_iter()
                                                    .find(|c| c.id == cid_value)
                                                    .map(|c| c.summary)
                                                    .unwrap_or_default()
                                            };
                                            let cid_polish = ch_id.clone();
                                            let polish_content = Signal::derive(move || {
                                                app_ctx
                                                    .chapters_map
                                                    .get()
                                                    .into_iter()
                                                    .find(|c| c.id == cid_polish)
                                                    .map(|c| c.summary)
                                                    .unwrap_or_default()
                                            });

                                            let cid_input = ch_id.clone();
                                            let apply_summary = Callback::new(move |new_val: String| {
                                                let mut map = app_ctx.chapters_map.get();
                                                let status = map
                                                    .iter()
                                                    .find(|c| c.id == cid_input)
                                                    .map(|c| c.status.clone())
                                                    .unwrap_or_else(|| "draft".to_string());
                                                let title = map
                                                    .iter()
                                                    .find(|c| c.id == cid_input)
                                                    .map(|c| c.title.clone())
                                                    .unwrap_or_default();
                                                if let Some(item) =
                                                    map.iter_mut().find(|c| c.id == cid_input)
                                                {
                                                    item.summary = new_val.clone();
                                                }
                                                app_ctx.chapters_map.set(map);

                                                // 当前章节同步到 current_chapter，Structure
                                                // 的 Effect 会据此刷新，不再各存一份。
                                                if let Some(mut cur) = app_ctx.current_chapter.get() {
                                                    if cur.id == cid_input {
                                                        cur.summary = new_val.clone();
                                                        app_ctx.current_chapter.set(Some(cur));
                                                    }
                                                }

                                                let cid = cid_input.clone();
                                                leptos::task::spawn_local(async move {
                                                    let _ = invoke_cmd("update_chapter_meta")
                                                        .arg("id", cid)
                                                        .arg("title", title)
                                                        .arg("summary", new_val)
                                                        .arg("status", status)
                                                        .send_unit()
                                                        .await;
                                                });
                                            });
                                            let on_summary_input = move |ev| {
                                                apply_summary.run(event_target_value(&ev));
                                            };

                                            view! {
                                                <div class="space-y-1.5 rounded-md border border-[var(--border-color)] bg-[var(--surface-subtle)] p-2 text-[11px]">
                                                    <div class="flex items-center justify-between gap-2">
                                                        <button type="button" class=format!("min-w-0 truncate rounded px-1 py-0.5 text-left font-semibold text-[var(--accent-color)] transition-colors hover:bg-[var(--accent-soft)] cursor-pointer {FOCUS}") title="点击跳转并编辑此章节" aria-label=move || format!("跳转并编辑章节 {}", chapter_title_aria()) on:click=move |_| on_jump_to_chapter(ch_id_for_jump.clone())>
                                                            "📄 " {chapter_title_text}
                                                        </button>
                                                        <div class="flex shrink-0 items-center gap-1.5">
                                                            <span class="text-[9px] text-[var(--text-muted)]">
                                                                {chapter_words} "字"
                                                            </span>
                                                            <PolishButton module_key="chapter_summary" content=polish_content on_adopt=apply_summary label="修饰" />
                                                        </div>
                                                    </div>
                                                    <input
                                                        type="text"
                                                        class=format!("w-full rounded-md border border-[var(--border-color)] bg-[var(--surface-raised)] px-1.5 py-1 text-[10px] text-[var(--text-secondary)] placeholder:text-[var(--text-muted)] {FOCUS}")
                                                        aria-label="章纲摘要"
                                                        placeholder="章纲摘要（一两句话总结）..."
                                                        prop:value=summary_value
                                                        on:input=on_summary_input
                                                    />
                                                </div>
                                            }
                                        }
                                    />
                                </div>
                            </div>
                        }
                    }
                />
            </div>
        </div>
    }
}
