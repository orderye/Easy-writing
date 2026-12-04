use crate::components::ai::polish_button::PolishButton;
use crate::components::settings_panel::loaders::load_list_for_novel;
use crate::state::AppContext;
use crate::tauri_api::invoke_cmd;
use leptos::prelude::*;
use shared_types::WorldviewEntry;
use std::collections::HashSet;


const CARD: &str = "rounded-lg border border-[var(--border-color)] bg-[var(--surface-raised)] shadow-2xs";
const DANGER_BUTTON: &str = "inline-flex items-center justify-center rounded-md p-1 text-xs text-[var(--text-muted)] transition-colors hover:bg-[var(--surface-subtle)] hover:text-[var(--danger-color)] cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--focus-ring)]";
const EMPTY: &str = "rounded-lg border border-dashed border-[var(--border-color)] bg-[var(--surface-subtle)] px-3 py-8 text-center text-xs text-[var(--text-muted)]";
const FOCUS: &str = "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--focus-ring)]";
const PRIMARY_BUTTON: &str = "inline-flex items-center justify-center gap-1 rounded-md bg-[var(--accent-color)] px-2.5 py-1 text-xs font-semibold text-[var(--text-inverse)] transition-colors hover:bg-[var(--accent-hover)] cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--focus-ring)]";

#[component]
pub fn WorldviewView(app_ctx: AppContext) -> impl IntoView {
    let entries = RwSignal::new(Vec::<WorldviewEntry>::new());
    let collapsed_groups = RwSignal::new(HashSet::<String>::new());

    let load_entries = move || {
        load_list_for_novel(app_ctx, "list_worldview", entries);
    };

    Effect::new(move |_| {
        load_entries();
    });

    let on_add_entry_to_group = move |group_name: String| {
        if let Some(novel) = app_ctx.current_novel.get() {
            let novel_id = novel.id;
            leptos::task::spawn_local(async move {
                let res = invoke_cmd("save_worldview")
                    .opt("id", None::<String>)
                    .arg("novel_id", novel_id)
                    .arg("group_name", group_name)
                    .arg("title", "新设定条目".to_string())
                    .arg("content", "".to_string())
                    .send::<WorldviewEntry>()
                    .await;

                if let Ok(new_entry) = res {
                    let mut list = entries.get();
                    list.push(new_entry);
                    entries.set(list);
                }
            });
        }
    };

    let on_delete_entry = move |id: String| {
        leptos::task::spawn_local(async move {
            let _ = invoke_cmd("delete_worldview")
                .arg("id", id)
                .send_unit()
                .await;
            load_entries();
        });
    };

    let toggle_group = move |group: String| {
        let mut set = collapsed_groups.get();
        if set.contains(&group) {
            set.remove(&group);
        } else {
            set.insert(group);
        }
        collapsed_groups.set(set);
    };

    let expand_all_groups = move || {
        collapsed_groups.set(HashSet::new());
    };

    let collapse_all_groups = move |groups: Vec<String>| {
        let set: HashSet<String> = groups.into_iter().collect();
        collapsed_groups.set(set);
    };

    view! {
        <div class="flex-1 min-h-0 overflow-y-auto p-3 space-y-3">
            // Actions & Group Expand/Collapse
            <div class="flex items-center justify-between gap-2 border-b border-[var(--border-color)] pb-1.5 text-xs">
                <div class="flex min-w-0 items-center gap-2">
                    <h2 class="truncate font-bold text-[var(--text-primary)]">"世界观设定"</h2>
                    <button type="button" class=format!("rounded px-1 py-0.5 text-[11px] text-[var(--text-muted)] transition-colors hover:bg-[var(--surface-subtle)] hover:text-[var(--text-primary)] cursor-pointer {FOCUS}") title="全部展开" aria-label="展开全部世界观分组" on:click=move |_| expand_all_groups()>
                        "展开"
                    </button>
                    <span aria-hidden="true" class="text-[var(--text-muted)]">"/"</span>
                    <button type="button" class=format!("rounded px-1 py-0.5 text-[11px] text-[var(--text-muted)] transition-colors hover:bg-[var(--surface-subtle)] hover:text-[var(--text-primary)] cursor-pointer {FOCUS}") title="全部折叠" aria-label="折叠全部世界观分组" on:click=move |_| {
                        let list = entries.get();
                        let all_groups = list.into_iter().map(|e| if e.group_name.is_empty() { "通用".to_string() } else { e.group_name }).collect::<Vec<_>>();
                        collapse_all_groups(all_groups);
                    }>
                        "折叠"
                    </button>
                </div>

                <button type="button" class=format!("{PRIMARY_BUTTON} shrink-0") aria-label="新增世界观条目" on:click=move |_| on_add_entry_to_group("通用".to_string())>
                    "+ 新增条目"
                </button>
            </div>

            // Grouped Accordion List with Search Filtering
            {move || {
                let query = app_ctx.settings_search_query.get().to_lowercase().trim().to_string();
                let all_entries = entries.get();

                let filtered = if query.is_empty() {
                    all_entries
                } else {
                    all_entries.into_iter().filter(|e| {
                        e.title.to_lowercase().contains(&query)
                            || e.content.to_lowercase().contains(&query)
                            || e.group_name.to_lowercase().contains(&query)
                    }).collect()
                };

                if filtered.is_empty() {
                    return view! {
                        <div class=format!("{EMPTY}") role="status">
                            {if query.is_empty() { "暂无世界观条目，点击右上角「+ 新增条目」" } else { "未找到匹配的世界观条目" }}
                        </div>
                    }.into_any();
                }

                // Group entries by group_name
                let mut groups_map: Vec<(String, Vec<WorldviewEntry>)> = Vec::new();
                for entry in filtered {
                    let g_name = if entry.group_name.trim().is_empty() {
                        "通用".to_string()
                    } else {
                        entry.group_name.trim().to_string()
                    };

                    if let Some(pos) = groups_map.iter().position(|(k, _)| k == &g_name) {
                        groups_map[pos].1.push(entry);
                    } else {
                        groups_map.push((g_name, vec![entry]));
                    }
                }

                view! {
                    <div class="space-y-3">
                        {groups_map.into_iter().map(|(grp_name, grp_entries)| {
                            let g_key_for_toggle = grp_name.clone();
                            let g_key_for_add = grp_name.clone();
                            let g_key_icon = grp_name.clone();
                            let g_key_aria = grp_name.clone();
                            let g_key_body = grp_name.clone();
                            let count = grp_entries.len();

                            view! {
                                <div class=format!("{CARD} overflow-hidden")>
                                    // Accordion Group Header
                                    <div class="flex items-center justify-between gap-2 border-b border-[var(--border-color)] bg-[var(--surface-subtle)] px-2.5 py-1.5 text-xs font-bold text-[var(--text-primary)]">
                                        <button type="button" class=format!("flex min-w-0 flex-1 items-center gap-1.5 rounded px-1 py-0.5 text-left transition-colors hover:bg-[var(--surface-raised)] cursor-pointer {FOCUS}") aria-expanded=move || (!collapsed_groups.get().contains(&g_key_aria)).to_string() on:click=move |_| toggle_group(g_key_for_toggle.clone())>
                                            <span aria-hidden="true" class="text-[10px] text-[var(--text-muted)]">
                                                {move || if collapsed_groups.get().contains(&g_key_icon) { "▶" } else { "▼" }}
                                            </span>
                                            <span class="truncate">{grp_name.clone()}</span>
                                            <span class="rounded-full bg-[var(--surface-raised)] px-1.5 py-0.5 text-[10px] font-normal text-[var(--text-muted)]">
                                                {count}
                                            </span>
                                        </button>

                                        <button type="button" class=format!("shrink-0 rounded px-1.5 py-0.5 text-[11px] font-medium text-[var(--accent-color)] transition-colors hover:bg-[var(--accent-soft)] cursor-pointer {FOCUS}") title="在此分组下新增" aria-label=format!("在分组 {} 下新增条目", grp_name) on:click=move |ev| {
                                            ev.stop_propagation();
                                            on_add_entry_to_group(g_key_for_add.clone());
                                        }>
                                            "+ 加项"
                                        </button>
                                    </div>

                                    // Accordion Body
                                    {move || {
                                        if collapsed_groups.get().contains(&g_key_body) {
                                            view! { <div class="hidden"></div> }.into_any()
                                        } else {
                                            view! {
                                                <div class="p-2 space-y-2.5">
                                                    {grp_entries.clone().into_iter().map(|entry| {
                                                        let e_id = entry.id.clone();
                                                        let del_id = entry.id.clone();
                                                        let group_signal = RwSignal::new(entry.group_name.clone());
                                                        let title = RwSignal::new(entry.title.clone());
                                                        let content = RwSignal::new(entry.content.clone());

                                                        // 输入时 400ms 防抖，失焦立即落库。
                                                        // 旧实现每个按键都写一次库，长文本编辑还会为每个
                                                        // 字符生成一条 setting_change 留档，审计表会被撑大。
                                                        let save_version = RwSignal::new(0u32);
                                                        let save_now = Callback::new(move |_| {
                                                            save_version.update(|v| *v += 1);
                                                            if let Some(novel) = app_ctx.current_novel.get() {
                                                                let nid = novel.id;
                                                                let eid = e_id.clone();
                                                                let new_grp = group_signal.get_untracked();
                                                                let new_title = title.get_untracked();
                                                                let new_content = content.get_untracked();
                                                                leptos::task::spawn_local(async move {
                                                                    let _ = invoke_cmd("save_worldview")
                                                                        .opt("id", Some(eid))
                                                                        .arg("novel_id", nid)
                                                                        .arg("group_name", new_grp)
                                                                        .arg("title", new_title)
                                                                        .arg("content", new_content)
                                                                        .send::<WorldviewEntry>()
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
                                                <div class="space-y-2 rounded-lg border border-[var(--border-color)] bg-[var(--surface-subtle)] p-2.5 shadow-2xs transition-colors hover:border-[var(--border-strong)]">
                                                            <div class="flex items-center justify-between gap-2">
                                                                <input
                                                                    type="text"
                                                                    class=format!("w-16 shrink-0 truncate rounded-md border border-[var(--border-color)] bg-[var(--surface-raised)] px-1.5 py-0.5 text-[11px] font-medium text-[var(--text-secondary)] {FOCUS}")
                                                                    aria-label="世界观条目所属分组"
                                                                        placeholder="分组"
                                                                        title="修改所属分组"
                                                                        prop:value=move || group_signal.get()
                                                                        on:input=move |ev| {
                                                                            group_signal.set(event_target_value(&ev));
                                                                            schedule_save();
                                                                        }
                                                                        on:change=move |_| save_now.run(())
                                                                    />
                                                                    <input
                                                                        type="text"
                                                                        class=format!("min-w-0 flex-1 truncate rounded-md border border-transparent bg-transparent px-1.5 py-0.5 text-xs font-semibold text-[var(--text-primary)] transition-colors hover:border-[var(--border-color)] focus:border-[var(--accent-color)] {FOCUS}")
                                                                        aria-label="世界观条目标题"
                                                                        prop:value=move || title.get()
                                                                        on:input=move |ev| {
                                                                            title.set(event_target_value(&ev));
                                                                            schedule_save();
                                                                        }
                                                                        on:change=move |_| save_now.run(())
                                                                    />
                                                                    <div class="flex items-center gap-1 shrink-0">
                                                                        <PolishButton module_key="worldview" content=content on_adopt=Callback::new(move |text| {
                                                                            content.set(text);
                                                                            save_now.run(());
                                                                        }) />
                                                                        <button type="button" class=format!("{DANGER_BUTTON}") title="删除此条目（移入回收站）" aria-label="删除世界观条目" on:click=move |_| on_delete_entry(del_id.clone())>
                                                                            "✕"
                                                                        </button>
                                                                    </div>
                                                                </div>
                                                                <textarea
                                                                    class=format!("min-h-[60px] w-full rounded-md border border-[var(--border-color)] bg-[var(--surface-raised)] p-2 font-serif text-xs leading-relaxed text-[var(--text-secondary)] placeholder:text-[var(--text-muted)] {FOCUS}")
                                                                    aria-label="世界观条目内容"
                                                                    placeholder="输入世界规则、地理、历史、派系术语……"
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
                                        }
                                    }}
                                </div>
                            }
                        }).collect::<Vec<_>>()}
                    </div>
                }.into_any()
            }}
        </div>
    }
}
