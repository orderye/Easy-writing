use crate::components::common::modal::ModalShell;
use crate::components::settings_panel::loaders::load_for_novel;
use crate::state::AppContext;
use crate::tauri_api::invoke_cmd;
use leptos::prelude::*;
use shared_types::TrashItem;

#[component]
pub fn TrashModal(is_open: RwSignal<bool>, app_ctx: AppContext) -> impl IntoView {
    let items = RwSignal::new(Vec::<TrashItem>::new());
    let is_loading = RwSignal::new(false);
    let operating_id = RwSignal::new(Option::<String>::None);
    let filter_type = RwSignal::new("all".to_string());
    let show_confirm_empty = RwSignal::new(false);
    // 已删除的作品：回收站的常规条目都以「当前作品」为作用域，
    // 而被删除的作品不属于任何作品，必须单独列出，否则删除作品无法找回。
    let deleted_novels = RwSignal::new(Vec::<TrashItem>::new());

    let load_trash = move || {
        is_loading.set(true);
        load_for_novel(app_ctx, "list_trash_items", items, move || {
            is_loading.set(false);
        });
        leptos::task::spawn_local(async move {
            if let Ok(list) = crate::tauri_api::invoke_no_args::<Vec<TrashItem>>("list_deleted_novels").await {
                deleted_novels.set(list);
            }
        });
    };

    let handle_restore_novel = move |id: String| {
        operating_id.set(Some(id.clone()));
        leptos::task::spawn_local(async move {
            let _ = invoke_cmd("restore_trash_item")
                .arg("item_type", "novel".to_string())
                .arg("item_id", id)
                .send_unit()
                .await;
            // 恢复后刷新作品列表，让它在作品管理器中可用
            crate::workspace::refresh_novels_list(app_ctx).await;
            operating_id.set(None);
            load_trash();
        });
    };

    let handle_purge_novel = move |id: String| {
        operating_id.set(Some(id.clone()));
        leptos::task::spawn_local(async move {
            let _ = invoke_cmd("purge_trash_item")
                .arg("item_type", "novel".to_string())
                .arg("item_id", id)
                .send_unit()
                .await;
            operating_id.set(None);
            load_trash();
        });
    };

    Effect::new(move |_| {
        if is_open.get() {
            load_trash();
        }
    });

    let refresh_structure_tree = move || {
        if let Some(novel) = app_ctx.current_novel.get() {
            let nid = novel.id;
            leptos::task::spawn_local(async move {
                if let Ok(vols) = invoke_cmd("list_volumes")
                    .arg("novel_id", nid)
                    .send::<Vec<shared_types::Volume>>()
                    .await
                {
                    app_ctx.volumes_list.set(vols);
                }
            });
        }
    };

    let handle_restore = move |item_type: String, item_id: String| {
        operating_id.set(Some(item_id.clone()));
        let t = item_type.clone();
        leptos::task::spawn_local(async move {
            let _ = invoke_cmd("restore_trash_item")
                .arg("item_type", item_type.clone())
                .arg("item_id", item_id)
                .send_unit()
                .await;
            operating_id.set(None);
            load_trash();
            if t == "volume" || t == "chapter" {
                refresh_structure_tree();
            }
        });
    };

    let handle_purge = move |item_type: String, item_id: String| {
        operating_id.set(Some(item_id.clone()));
        leptos::task::spawn_local(async move {
            let _ = invoke_cmd("purge_trash_item")
                .arg("item_type", item_type)
                .arg("item_id", item_id)
                .send_unit()
                .await;
            operating_id.set(None);
            load_trash();
        });
    };

    let handle_empty_trash = move || {
        if let Some(novel) = app_ctx.current_novel.get() {
            let nid = novel.id;
            leptos::task::spawn_local(async move {
                let _ = invoke_cmd("empty_trash")
                    .arg("novel_id", nid)
                    .send_unit()
                    .await;
                show_confirm_empty.set(false);
                load_trash();
            });
        }
    };

    let get_filtered_items = move || {
        let list = items.get();
        let f = filter_type.get();
        if f == "all" {
            list
        } else {
            list.into_iter().filter(|i| i.item_type == f).collect()
        }
    };

    view! {
        {move || {
            if !is_open.get() {
                return view! { <div class="hidden"></div> }.into_any();
            }

            view! {
                <ModalShell on_close=Callback::new(move |_| is_open.set(false)) overlay="z-50 items-center justify-center bg-black/35 backdrop-blur-xs p-6 select-none animate-in fade-in duration-200">
                    <div class="surface-modal border border-[var(--border-color)] rounded-xl shadow-2xl w-full max-w-4xl h-[min(85dvh,820px)] max-h-[calc(100dvh-2rem)] flex flex-col overflow-hidden text-[var(--text-primary)]">
                        // Header
                        <div class="px-6 py-4 border-b border-[var(--border-color)] flex items-center justify-between surface-subtle">
                            <div class="flex items-center gap-3">
                                <span class="text-xl">"🗑️"</span>
                                <div>
                                    <h2 class="text-base font-bold text-[var(--text-primary)]">
                                        "回收站 (Recycle Bin)"
                                    </h2>
                                    <p class="text-xs text-[var(--text-muted)]">
                                        "误删的卷、章、世界观、角色和剧情均可在此完整找回或彻底抹除。"
                                    </p>
                                </div>
                            </div>
                            <button
                                class="p-1 rounded-lg text-[var(--text-muted)] hover:text-[var(--text-secondary)] hover:bg-[var(--surface-subtle)] transition-colors text-lg cursor-pointer"
                                title="关闭"
                                on:click=move |_| is_open.set(false)
                            >
                                "✕"
                            </button>
                        </div>

                        // Filter Toolbar
                        <div class="px-6 py-2.5 surface-subtle border-b border-[var(--border-color)] flex items-center justify-between">
                            <div class="flex items-center gap-2">
                                <span class="text-xs font-semibold text-[var(--text-muted)] mr-1">"类型筛选:"</span>
                                {[("all", "全部"), ("volume", "卷目"), ("chapter", "章节"), ("worldview", "世界观"), ("character", "角色"), ("plot", "剧情")].into_iter().map(|(key, label)| {
                                    let is_active = move || filter_type.get() == key;
                                    view! {
                                        <button
                                            class=move || {
                                                format!(
                                                    "px-2.5 py-1 text-xs rounded-md transition-colors cursor-pointer {}",
                                                    if is_active() {
                                                        "surface-raised font-bold text-[var(--accent-color)] shadow-xs border border-[var(--border-color)]"
                                                    } else {
                                                        "text-[var(--text-secondary)] hover:bg-[var(--surface-subtle)]"
                                                    }
                                                )
                                            }
                                            on:click=move |_| filter_type.set(key.to_string())
                                        >
                                            {label}
                                        </button>
                                    }
                                }).collect::<Vec<_>>()}
                            </div>

                            <div class="flex items-center gap-3">
                                <span class="text-xs text-[var(--text-muted)]">
                                    {move || format!("共 {} 项已废弃", get_filtered_items().len())}
                                </span>

                                {move || {
                                    if items.get().is_empty() {
                                        view! { <span></span> }.into_any()
                                    } else {
                                        view! {
                                            <button
                                                class="px-2.5 py-1 text-xs rounded-md font-semibold text-[var(--danger-color)] hover:bg-[var(--surface-subtle)] border border-[var(--border-color)] transition-colors cursor-pointer"
                                                on:click=move |_| show_confirm_empty.set(true)
                                            >
                                                "清空回收站"
                                            </button>
                                        }.into_any()
                                    }
                                }}
                            </div>
                        </div>

                        // Confirm Empty Modal Dialog
                        {move || {
                            if show_confirm_empty.get() {
                                view! {
                                    <div class="px-6 py-3 bg-[var(--surface-subtle)] border-b border-[var(--border-color)] flex items-center justify-between animate-in fade-in">
                                        <div class="flex items-center gap-2 text-[var(--danger-color)] text-xs font-semibold">
                                            <span>"⚠️"</span>
                                            <span>"确定要彻底清空回收站吗？此操作无法撤销，所有回收站内容将被物理删除！"</span>
                                        </div>
                                        <div class="flex items-center gap-2">
                                            <button
                                                class="px-3 py-1 text-xs rounded surface-subtle text-[var(--text-secondary)] font-medium hover:bg-[var(--surface-subtle)] cursor-pointer"
                                                on:click=move |_| show_confirm_empty.set(false)
                                            >
                                                "取消"
                                            </button>
                                            <button
                                                class="px-3 py-1 text-xs rounded bg-[var(--danger-color)] text-white font-bold hover:bg-[var(--danger-hover)] shadow-xs cursor-pointer"
                                                on:click=move |_| handle_empty_trash()
                                            >
                                                "确认清空"
                                            </button>
                                        </div>
                                    </div>
                                }.into_any()
                            } else {
                                view! { <span></span> }.into_any()
                            }
                        }}

                        // Main Content: List of trash items
                        <div class="flex-1 overflow-y-auto p-6 space-y-3">
                            // 已删除的作品（跨作品作用域，与下方按作品筛选的条目分开呈现）
                            {move || {
                                let novels = deleted_novels.get();
                                if novels.is_empty() {
                                    return view! { <div></div> }.into_any();
                                }
                                view! {
                                    <div class="space-y-2 pb-3 mb-1 border-b border-[var(--border-color)]">
                                        <div class="flex items-center gap-2">
                                            <span class="text-xs font-bold text-[var(--danger-color)]">"已删除的作品"</span>
                                            <span class="text-[10px] px-1.5 py-0.5 rounded-full bg-[var(--surface-subtle)] text-[var(--danger-color)] font-semibold">
                                                {format!("{} 个", novels.len())}
                                            </span>
                                        </div>
                                        <p class="text-[11px] text-[var(--text-muted)]">
                                            "作品及其全部内容已被移入废弃状态。恢复后可在左栏「📚 作品」中切换过去。"
                                        </p>
                                        <For
                                            each=move || deleted_novels.get()
                                            key=|t| t.id.clone()
                                            children=move |item| {
                                                let rid = item.id.clone();
                                                let pid = item.id.clone();
                                                let is_busy_restore = {
                                                    let id = item.id.clone();
                                                    move || operating_id.get().as_deref() == Some(id.as_str())
                                                };
                                                let is_busy_purge = {
                                                    let id = item.id.clone();
                                                    move || operating_id.get().as_deref() == Some(id.as_str())
                                                };
                                                view! {
                                                    <div class="flex items-center justify-between p-3 rounded-lg border border-[var(--border-color)] bg-[var(--surface-subtle)]">
                                                        <div class="min-w-0">
                                                            <div class="flex items-center gap-2">
                                                                <span class="px-1.5 py-0.5 text-[10px] rounded border font-semibold bg-[var(--surface-subtle)] text-[var(--danger-color)] border-[var(--border-color)]">
                                                                    "作品"
                                                                </span>
                                                                <span class="font-bold text-sm text-[var(--text-secondary)] truncate">
                                                                    {item.title.clone()}
                                                                </span>
                                                            </div>
                                                            <div class="text-[10px] text-[var(--text-muted)] mt-0.5">
                                                                "删除于 " {item.deleted_at.clone()}
                                                            </div>
                                                        </div>
                                                        <div class="flex items-center gap-1.5 shrink-0">
                                                            <button
                                                                class="px-2.5 py-1 text-xs bg-[var(--surface-subtle)] text-[var(--success-color)] border border-[var(--border-color)] rounded-md hover:bg-[var(--surface-subtle)] transition-colors cursor-pointer disabled:opacity-40"
                                                                disabled=is_busy_restore
                                                                on:click=move |_| handle_restore_novel(rid.clone())
                                                            >
                                                                "恢复"
                                                            </button>
                                                            <button
                                                                class="px-2.5 py-1 text-xs text-[var(--danger-color)] border border-[var(--border-color)] rounded-md hover:bg-[var(--surface-subtle)] transition-colors cursor-pointer disabled:opacity-40"
                                                                disabled=is_busy_purge
                                                                title="彻底删除，不可恢复"
                                                                on:click=move |_| handle_purge_novel(pid.clone())
                                                            >
                                                                "彻底删除"
                                                            </button>
                                                        </div>
                                                    </div>
                                                }
                                            }
                                        />
                                    </div>
                                }.into_any()
                            }}

                            {move || {
                                if is_loading.get() {
                                    return view! {
                                        <div class="p-12 text-center text-xs text-[var(--text-muted)]">
                                            <span class="inline-block animate-spin mr-1">"↻"</span>
                                            "加载回收站项目..."
                                        </div>
                                    }.into_any();
                                }

                                let list = get_filtered_items();

                                if list.is_empty() {
                                    return view! {
                                        <div class="p-16 text-center text-xs text-[var(--text-muted)]">
                                            <p class="text-2xl mb-2">"🍃"</p>
                                            <p class="text-sm font-semibold text-[var(--text-secondary)]">"回收站空空如也"</p>
                                            <p class="mt-1 text-[var(--text-muted)]">"被删除的卷目、章节与设定将暂存于此，随时可以找回。"</p>
                                        </div>
                                    }.into_any();
                                }

                                view! {
                                    <div class="space-y-3">
                                        {list.into_iter().map(|item| {
                                            let (badge_text, badge_class) = match item.item_type.as_str() {
                                                "volume" => ("卷目", "bg-[var(--surface-subtle)] text-[var(--warning-color)] border-[var(--border-color)]"),
                                                "chapter" => ("章节", "bg-[var(--surface-subtle)] text-[var(--accent-color)] border-[var(--border-color)]"),
                                                "character" => ("角色", "bg-[var(--surface-subtle)] text-[var(--success-color)] border-[var(--border-color)]"),
                                                "plot" => ("剧情", "bg-[var(--surface-subtle)] text-[var(--accent-color)] border-[var(--border-color)]"),
                                                _ => ("世界观", "bg-cyan-100 text-cyan-700 dark:bg-cyan-950 dark:text-cyan-300 border-cyan-300 dark:border-cyan-800"),
                                            };

                                            let type_for_restore = item.item_type.clone();
                                            let id_for_restore = item.id.clone();
                                            let type_for_purge = item.item_type.clone();
                                            let id_for_purge = item.id.clone();
                                            let item_title = item.title;
                                            let item_snippet = item.snippet;
                                            let item_deleted_at = item.deleted_at;

                                            let id_for_op1 = item.id.clone();
                                            let id_for_op2 = item.id.clone();

                                            view! {
                                                <div class="p-3.5 rounded-xl border border-[var(--border-color)] surface-subtle flex items-center justify-between gap-4 shadow-xs hover:border-[var(--border-color)] transition-colors">
                                                    <div class="flex items-center gap-3 flex-1 min-w-0">
                                                        <span class=format!("text-xs px-2 py-0.5 rounded border font-semibold shrink-0 {}", badge_class)>
                                                            {badge_text}
                                                        </span>

                                                        <div class="flex-1 min-w-0">
                                                            <div class="flex items-center gap-2">
                                                                <h4 class="text-sm font-bold text-[var(--text-primary)] truncate">
                                                                    {item_title}
                                                                </h4>
                                                                <span class="text-xs text-[var(--text-muted)] font-mono shrink-0">
                                                                    "删除于 " {item_deleted_at}
                                                                </span>
                                                            </div>
                                                            {if !item_snippet.is_empty() {
                                                                view! {
                                                                    <p class="text-xs text-[var(--text-muted)] truncate mt-0.5 font-serif">
                                                                        {item_snippet}
                                                                    </p>
                                                                }.into_any()
                                                            } else {
                                                                view! { <span></span> }.into_any()
                                                            }}
                                                        </div>
                                                    </div>

                                                    <div class="flex items-center gap-2 shrink-0">
                                                        <button
                                                            class="px-3 py-1 rounded-lg text-xs font-semibold bg-[var(--surface-subtle)] hover:bg-[var(--surface-subtle)] text-[var(--accent-color)] border border-[var(--border-color)] shadow-xs flex items-center gap-1 transition-colors cursor-pointer disabled:opacity-50"
                                                            disabled=move || operating_id.get().as_deref() == Some(&id_for_op1)
                                                            on:click=move |_| handle_restore(type_for_restore.clone(), id_for_restore.clone())
                                                        >
                                                            <span>"⎌"</span>
                                                            "恢复"
                                                        </button>

                                                        <button
                                                            class="px-2.5 py-1 rounded-lg text-xs font-semibold bg-[var(--surface-subtle)] hover:bg-[var(--surface-subtle)] text-[var(--danger-color)] border border-[var(--border-color)] transition-colors cursor-pointer disabled:opacity-50"
                                                            disabled=move || operating_id.get().as_deref() == Some(&id_for_op2)
                                                            title="物理彻底抹除"
                                                            on:click=move |_| handle_purge(type_for_purge.clone(), id_for_purge.clone())
                                                        >
                                                            <span>"✕"</span>
                                                            "彻底删除"
                                                        </button>
                                                    </div>
                                                </div>
                                            }
                                        }).collect::<Vec<_>>()}
                                    </div>
                                }.into_any()
                            }}
                        </div>
                    </div>
                </ModalShell>
            }.into_any()
        }}
    }
}
