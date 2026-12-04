use crate::components::ai::polish_button::PolishButton;
use crate::components::settings_panel::loaders::load_list_for_novel;
use crate::state::AppContext;
use crate::tauri_api::invoke_cmd;
use leptos::prelude::*;
use shared_types::PlotItem;

const FOCUS: &str = "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--focus-ring)]";

const DANGER_BUTTON: &str = "inline-flex items-center justify-center rounded-md p-1 text-xs text-[var(--text-muted)] transition-colors hover:bg-[var(--surface-subtle)] hover:text-[var(--danger-color)] cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--focus-ring)]";
const EMPTY: &str = "rounded-lg border border-dashed border-[var(--border-color)] bg-[var(--surface-subtle)] px-3 py-8 text-center text-xs text-[var(--text-muted)]";
const PRIMARY_BUTTON: &str = "inline-flex items-center justify-center gap-1 rounded-md bg-[var(--accent-color)] px-2.5 py-1 text-xs font-semibold text-[var(--text-inverse)] transition-colors hover:bg-[var(--accent-hover)] cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--focus-ring)]";

#[component]
pub fn PlotLinesView(app_ctx: AppContext) -> impl IntoView {
    let plots = RwSignal::new(Vec::<PlotItem>::new());

    let load_plots = move || {
        load_list_for_novel(app_ctx, "list_plots", plots);
    };

    Effect::new(move |_| {
        load_plots();
    });

    let on_add_plot = move |_| {
        if let Some(novel) = app_ctx.current_novel.get() {
            let novel_id = novel.id;
            // 传当前打开的章节 id：人工新建伏笔才有埋设章节，看板才能算「距今章数」
            let chapter_id = app_ctx.current_chapter.get().map(|c| c.id);
            leptos::task::spawn_local(async move {
                let res = invoke_cmd("save_plot")
                    .opt("id", None::<String>)
                    .arg("novel_id", novel_id)
                    .arg("title", "新事件/伏笔".to_string())
                    .arg("content", "".to_string())
                    .arg("kind", "foreshadow".to_string())
                    .arg("status", "planted".to_string())
                    .opt("chapter_id", chapter_id)
                    .send::<PlotItem>()
                    .await;

                if let Ok(new_p) = res {
                    let mut list = plots.get();
                    list.push(new_p);
                    plots.set(list);
                }
            });
        }
    };

    let on_delete_plot = move |id: String| {
        leptos::task::spawn_local(async move {
            let _ = invoke_cmd("delete_plot").arg("id", id).send_unit().await;
            load_plots();
        });
    };

    view! {
        <div class="flex-1 min-h-0 overflow-y-auto p-3 space-y-3">
            <div class="flex items-center justify-between gap-2 border-b border-[var(--border-color)] pb-1.5 text-xs">
                <h2 class="font-bold text-[var(--text-primary)]">"剧情与伏笔"</h2>
                <button type="button" class=format!("{PRIMARY_BUTTON} shrink-0") aria-label="新增伏笔或事件" on:click=on_add_plot>
                    "+ 新增伏笔/事件"
                </button>
            </div>

            {move || {
                let query = app_ctx.settings_search_query.get().to_lowercase().trim().to_string();
                let all_plots = plots.get();

                let filtered = if query.is_empty() {
                    all_plots
                } else {
                    all_plots.into_iter().filter(|p| {
                        p.title.to_lowercase().contains(&query)
                            || p.content.to_lowercase().contains(&query)
                    }).collect()
                };

                if filtered.is_empty() {
                    return view! {
                        <div class=format!("{EMPTY}") role="status">
                            {if query.is_empty() { "暂无剧情伏笔，点击右上角「+ 新增伏笔/事件」" } else { "未找到匹配的剧情或伏笔" }}
                        </div>
                    }.into_any();
                }

                view! {
                    <div class="space-y-3">
                        {filtered.into_iter().map(|plot| {
                            let p_id = plot.id.clone();
                            let del_id = plot.id.clone();
                            let title = RwSignal::new(plot.title.clone());
                            let content = RwSignal::new(plot.content.clone());
                            let status = RwSignal::new(plot.status.clone());
                            let kind = plot.kind.clone();

                            // 输入时 400ms 防抖，失焦/点状态/采纳润色立即落库。
                            // 旧实现每个按键都写一次库，并为每个字符生成一条留档。
                            let save_version = RwSignal::new(0u32);
                            let save_now = Callback::new(move |_| {
                                save_version.update(|v| *v += 1);
                                if let Some(novel) = app_ctx.current_novel.get() {
                                    let nid = novel.id;
                                    let pid = p_id.clone();
                                    let k = kind.clone();
                                    let new_title = title.get_untracked();
                                    let new_content = content.get_untracked();
                                    let new_status = status.get_untracked();
                                    leptos::task::spawn_local(async move {
                                        let _ = invoke_cmd("save_plot")
                                            .opt("id", Some(pid))
                                            .arg("novel_id", nid)
                                            .arg("title", new_title)
                                            .arg("content", new_content)
                                            .arg("kind", k)
                                            .arg("status", new_status)
                                            .opt("chapter_id", None::<String>)
                                            .send::<PlotItem>()
                                            .await;
                                    });
                                }
                            });
                            let schedule_save = move || {
                                let v = save_version.get_untracked() + 1;
                                save_version.set(v);
                                leptos::task::spawn_local(async move {
                                    gloo_timers::future::TimeoutFuture::new(400).await;
                                    if save_version.get_untracked() == v {
                                        save_now.run(());
                                    }
                                });
                            };

                            view! {
                                <div class="space-y-2 rounded-lg border border-[var(--border-color)] bg-[var(--surface-raised)] p-2.5 shadow-2xs transition-colors hover:border-[var(--border-strong)]">
                                    <div class="flex items-center justify-between gap-2">
                                        <div class="flex items-center gap-1.5 flex-1 min-w-0">
                                            <span class="text-sm">"📌"</span>
                                            <input
                                                type="text"
                                                class=format!("min-w-0 flex-1 truncate rounded-md border border-transparent bg-transparent px-1.5 py-0.5 text-xs font-semibold text-[var(--text-primary)] transition-colors hover:border-[var(--border-color)] focus:border-[var(--accent-color)] {FOCUS}")
                                                aria-label="剧情或伏笔标题"
                                                prop:value=move || title.get()
                                                on:input=move |ev| {
                                                    title.set(event_target_value(&ev));
                                                    schedule_save();
                                                }
                                                on:change=move |_| save_now.run(())
                                            />
                                        </div>
                                        <div class="flex items-center gap-1.5 shrink-0">
                                            <button
                                                class=move || {
                                                    let state = if status.get() == "planted" { "border-[var(--warning-color)] bg-[var(--surface-subtle)] text-[var(--warning-color)]" } else { "border-[var(--success-color)] bg-[var(--surface-subtle)] text-[var(--success-color)]" };
                                                    format!("rounded-md border px-1.5 py-1 text-[10px] font-medium cursor-pointer {} {}", state, FOCUS)
                                                }
                                                aria-label=move || if status.get() == "planted" { "标记伏笔为已回收" } else { "标记伏笔为已埋设" }
                                                on:click=move |_| {
                                                    status.update(|s| {
                                                        *s = if *s == "planted" { "resolved".to_string() } else { "planted".to_string() };
                                                    });
                                                    save_now.run(());
                                                }
                                            >
                                                {move || if status.get() == "planted" { "已埋设" } else { "已回收" }}
                                            </button>
                                            <PolishButton module_key="plot" content=content on_adopt=Callback::new(move |text| {
                                                content.set(text);
                                                save_now.run(());
                                            }) />
                                            <button type="button" class=format!("{DANGER_BUTTON}") title="删除伏笔/事件（移入回收站）" aria-label="删除伏笔或事件" on:click=move |_| on_delete_plot(del_id.clone())>
                                                "✕"
                                            </button>
                                        </div>
                                    </div>
                                    <textarea
                                        class=format!("min-h-[50px] w-full rounded-md border border-[var(--border-color)] bg-[var(--surface-subtle)] p-2 font-serif text-xs leading-relaxed text-[var(--text-secondary)] placeholder:text-[var(--text-muted)] {FOCUS}")
                                        aria-label="剧情或伏笔内容"
                                        placeholder="输入戏剧冲突、伏笔埋设细节或回收节点……"
                                        prop:value=move || content.get()
                                        on:input=move |ev| {
                                            content.set(event_target_value(&ev));
                                            schedule_save();
                                        }
                                        on:change=move |_| save_now.run(())
                                    ></textarea>
                                </div>
                            }
                        }).collect::<Vec<_>>()}
                    </div>
                }.into_any()
            }}
        </div>
    }
}
