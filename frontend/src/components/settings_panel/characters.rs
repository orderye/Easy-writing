use crate::components::ai::polish_button::PolishButton;
use crate::components::settings_panel::character_explosion_modal::CharacterExplosionModal;
use crate::components::settings_panel::character_graph_view::CharacterGraphView;
use crate::components::settings_panel::loaders::load_list_for_novel;
use crate::state::AppContext;
use crate::tauri_api::invoke_cmd;
use leptos::prelude::*;
use shared_types::{Character, CharacterRelation, ExplodedProfile};
use std::collections::HashMap;

const FOCUS: &str = "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--focus-ring)]";

const DANGER_BUTTON: &str = "inline-flex items-center justify-center rounded-md p-1 text-xs text-[var(--text-muted)] transition-colors hover:bg-[var(--surface-subtle)] hover:text-[var(--danger-color)] cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--focus-ring)]";
const EMPTY: &str = "rounded-lg border border-dashed border-[var(--border-color)] bg-[var(--surface-subtle)] px-3 py-8 text-center text-xs text-[var(--text-muted)]";
const INPUT: &str = "rounded-md border border-[var(--border-color)] bg-[var(--surface-raised)] text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--focus-ring)]";
const PRIMARY_BUTTON: &str = "inline-flex items-center justify-center gap-1 rounded-md bg-[var(--accent-color)] px-2.5 py-1 text-xs font-semibold text-[var(--text-inverse)] transition-colors hover:bg-[var(--accent-hover)] cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--focus-ring)]";

#[component]
pub fn CharactersView(app_ctx: AppContext) -> impl IntoView {
    let characters = RwSignal::new(Vec::<Character>::new());
    let relations = RwSignal::new(Vec::<CharacterRelation>::new());
    let active_sub_tab = RwSignal::new("cards".to_string()); // "cards" | "nebula" | "relations"
    let inspecting_character = RwSignal::new(Option::<Character>::None);

    // New relation form inputs
    let new_from_id = RwSignal::new(String::new());
    let new_to_id = RwSignal::new(String::new());
    let new_rel_name = RwSignal::new(String::new());
    let new_desc = RwSignal::new(String::new());

    let load_characters = move || {
        load_list_for_novel(app_ctx, "list_characters", characters);
    };

    let load_relations = move || {
        load_list_for_novel(app_ctx, "list_character_relations", relations);
    };

    Effect::new(move |_| {
        load_characters();
        load_relations();
    });

    let on_add_char = move |_| {
        if let Some(novel) = app_ctx.current_novel.get() {
            let novel_id = novel.id;
            leptos::task::spawn_local(async move {
                let res = invoke_cmd("save_character")
                    .opt("id", None::<String>)
                    .arg("novel_id", novel_id)
                    .arg("name", "新角色".to_string())
                    .arg("aliases", "[]".to_string())
                    .arg("profile", "".to_string())
                    .send::<Character>()
                    .await;

                if let Ok(new_ch) = res {
                    let mut list = characters.get();
                    list.push(new_ch);
                    characters.set(list);
                }
            });
        }
    };

    let on_delete_char = move |id: String| {
        leptos::task::spawn_local(async move {
            let _ = invoke_cmd("delete_character")
                .arg("id", id)
                .send_unit()
                .await;
            load_characters();
            load_relations();
        });
    };

    let on_create_relation = move |_| {
        let from_id = new_from_id.get();
        let to_id = new_to_id.get();
        let rel_name = new_rel_name.get();
        let desc = new_desc.get();

        if from_id.is_empty() || to_id.is_empty() || rel_name.trim().is_empty() || from_id == to_id
        {
            return;
        }

        if let Some(novel) = app_ctx.current_novel.get() {
            let nid = novel.id;
            leptos::task::spawn_local(async move {
                let res = invoke_cmd("save_character_relation")
                    .opt("id", None::<String>)
                    .arg("novel_id", nid)
                    .arg("from_char_id", from_id)
                    .arg("to_char_id", to_id)
                    .arg("relation_name", rel_name.trim().to_string())
                    .arg("description", desc.trim().to_string())
                    .send::<CharacterRelation>()
                    .await;

                if let Ok(new_rel) = res {
                    let mut list = relations.get();
                    list.push(new_rel);
                    relations.set(list);
                    new_rel_name.set(String::new());
                    new_desc.set(String::new());
                }
            });
        }
    };

    let on_delete_relation = move |rel_id: String| {
        leptos::task::spawn_local(async move {
            let _ = invoke_cmd("delete_character_relation")
                .arg("id", rel_id)
                .send_unit()
                .await;
            load_relations();
        });
    };

    view! {
        <div class="flex-1 min-h-0 overflow-y-auto p-3 space-y-3">
            // Sub-tab switcher: Cards vs Nebula Graph vs Relations Form
            <div class="flex items-center justify-between gap-2 border-b border-[var(--border-color)] pb-1.5 text-xs">
                <div class="flex min-w-0 items-center gap-0.5 rounded-md bg-[var(--surface-subtle)] p-0.5 text-[11px] font-medium" role="tablist" aria-label="角色视图">
                    <button
                        type="button"
                        role="tab"
                        aria-selected=move || (active_sub_tab.get() == "cards").to_string()
                        class=move || format!("rounded px-2 py-1 transition-colors cursor-pointer {} {}", if active_sub_tab.get() == "cards" { "bg-[var(--surface-raised)] font-bold text-[var(--accent-color)] shadow-2xs" } else { "text-[var(--text-muted)] hover:bg-[var(--surface-raised)] hover:text-[var(--text-primary)]" }, FOCUS)
                        on:click=move |_| active_sub_tab.set("cards".to_string())
                    >
                        "👤 角色卡"
                    </button>
                    <button
                        type="button"
                        role="tab"
                        aria-selected=move || (active_sub_tab.get() == "nebula").to_string()
                        class=move || format!("rounded px-2 py-1 transition-colors cursor-pointer {} {}", if active_sub_tab.get() == "nebula" { "bg-[var(--surface-raised)] font-bold text-[var(--warning-color)] shadow-2xs" } else { "text-[var(--text-muted)] hover:bg-[var(--surface-raised)] hover:text-[var(--text-primary)]" }, FOCUS)
                        on:click=move |_| active_sub_tab.set("nebula".to_string())
                    >
                        "🌌 星云爆炸图"
                    </button>
                    <button
                        type="button"
                        role="tab"
                        aria-selected=move || (active_sub_tab.get() == "relations").to_string()
                        class=move || format!("rounded px-2 py-1 transition-colors cursor-pointer {} {}", if active_sub_tab.get() == "relations" { "bg-[var(--surface-raised)] font-bold text-[var(--accent-color)] shadow-2xs" } else { "text-[var(--text-muted)] hover:bg-[var(--surface-raised)] hover:text-[var(--text-primary)]" }, FOCUS)
                        on:click=move |_| active_sub_tab.set("relations".to_string())
                    >
                        "🔗 关系管理"
                    </button>
                </div>

                {move || if active_sub_tab.get() == "cards" {
                    view! {
                        <button type="button" class=format!("{PRIMARY_BUTTON} shrink-0") aria-label="新增角色" on:click=on_add_char>
                            "+ 新增角色"
                        </button>
                    }.into_any()
                } else if active_sub_tab.get() == "nebula" {
                    view! {
                        <span class="shrink-0 text-[10px] font-medium text-[var(--warning-color)]" role="status">
                            "★ " {move || characters.get().len()} " 节点 / " {move || relations.get().len()} " 羁绊"
                        </span>
                    }.into_any()
                } else {
                    view! { <span class="shrink-0 text-[10px] text-[var(--text-muted)]" role="status">"共 " {move || relations.get().len()} " 条关系"</span> }.into_any()
                }}
            </div>

            // View 1: Cards View
            {move || if active_sub_tab.get() == "cards" {
                let query = app_ctx.settings_search_query.get().to_lowercase().trim().to_string();
                let all_chars = characters.get();

                let filtered = if query.is_empty() {
                    all_chars
                } else {
                    all_chars.into_iter().filter(|c| {
                        c.name.to_lowercase().contains(&query)
                            || c.aliases.to_lowercase().contains(&query)
                            || c.profile.to_lowercase().contains(&query)
                    }).collect()
                };

                if filtered.is_empty() {
                    return view! {
                        <div class=format!("{EMPTY}") role="status">
                            {if query.is_empty() { "暂无角色卡，点击右上角「+ 新增角色」" } else { "未找到匹配的角色卡" }}
                        </div>
                    }.into_any();
                }

                view! {
                    <div class="space-y-3">
                        {filtered.into_iter().map(|ch| {
                            let ch_id = ch.id.clone();
                            let del_id = ch.id.clone();
                            let ch_modal = ch.clone();
                            let name = RwSignal::new(ch.name.clone());
                            let profile = RwSignal::new(ch.profile.clone());
                            let aliases = RwSignal::new(ch.aliases.clone());

                            let ep = ExplodedProfile::parse_from_str(&ch.profile);
                            let faction_name = if ep.faction.is_empty() { "默认阵营".to_string() } else { ep.faction };
                            let has_exploded = !ep.core.desire.is_empty() || !ep.appearance.features.is_empty();

                            // 输入时 400ms 防抖，失焦/采纳润色立即落库。
                            // 旧实现每个按键都写一次库，并为每个字符生成一条留档。
                            let save_version = RwSignal::new(0u32);
                            let save_now = Callback::new(move |_| {
                                save_version.update(|v| *v += 1);
                                if let Some(novel) = app_ctx.current_novel.get() {
                                    let nid = novel.id;
                                    let cid = ch_id.clone();
                                    let new_name = name.get_untracked();
                                    let new_profile = profile.get_untracked();
                                    let new_aliases = aliases.get_untracked();
                                    leptos::task::spawn_local(async move {
                                        let _ = invoke_cmd("save_character")
                                            .opt("id", Some(cid))
                                            .arg("novel_id", nid)
                                            .arg("name", new_name)
                                            .arg("aliases", new_aliases)
                                            .arg("profile", new_profile)
                                            .send::<Character>()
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
                                            <span class="text-sm">"👤"</span>
                                            <input
                                                type="text"
                                                class=format!("min-w-0 flex-1 truncate rounded-md border border-transparent bg-transparent px-1.5 py-0.5 text-xs font-semibold text-[var(--text-primary)] transition-colors hover:border-[var(--border-color)] focus:border-[var(--accent-color)] {FOCUS}")
                                                aria-label="角色名称"
                                                prop:value=move || name.get()
                                                on:input=move |ev| {
                                                    name.set(event_target_value(&ev));
                                                    schedule_save();
                                                }
                                                on:change=move |_| save_now.run(())
                                            />
                                            <span class="shrink-0 rounded bg-[var(--surface-subtle)] px-1.5 py-0.5 text-[10px] text-[var(--text-muted)]">
                                                {faction_name}
                                            </span>
                                        </div>
                                        <div class="flex items-center gap-1 shrink-0">
                                            // 6-Dimension Explosion Trigger Button
                                            <button
                                                class=format!(
                                                    "inline-flex items-center justify-center rounded-md border px-2 py-1 text-[11px] font-semibold transition-colors cursor-pointer {} {}",
                                                    if has_exploded {
                                                        "border-[var(--accent-color)] bg-[var(--accent-soft)] text-[var(--accent-color)] hover:bg-[var(--surface-subtle)]"
                                                    } else {
                                                        "border-[var(--border-color)] bg-[var(--surface-subtle)] text-[var(--text-secondary)] hover:bg-[var(--surface-raised)]"
                                                    },
                                                    FOCUS,
                                                )
                                                title="打开该角色的 6 维全息解构爆炸图"
                                                aria-label="打开角色六维解构"
                                                on:click=move |_| inspecting_character.set(Some(ch_modal.clone()))
                                            >
                                                "💥 6维爆炸"
                                            </button>
                                            <PolishButton module_key="character" content=profile on_adopt=Callback::new(move |text| {
                                                profile.set(text);
                                                save_now.run(());
                                            }) />
                                            <button type="button" class=format!("{DANGER_BUTTON}") title="删除角色（移入回收站）" aria-label="删除角色" on:click=move |_| on_delete_char(del_id.clone())>
                                                "✕"
                                            </button>
                                        </div>
                                    </div>

                                    {if has_exploded {
                                        view! {
                                            <div class="space-y-1 rounded-lg border border-[var(--border-color)] bg-[var(--surface-subtle)] p-2 text-[11px] text-[var(--text-secondary)]">
                                                {if !ep.core.desire.is_empty() {
                                                    view! { <p class="truncate"><span class="font-semibold text-[var(--accent-color)]">"欲求："</span> {ep.core.desire}</p> }.into_any()
                                                } else { view! { <div></div> }.into_any() }}
                                                {if !ep.core.flaw.is_empty() {
                                                    view! { <p class="truncate"><span class="font-semibold text-[var(--danger-color)]">"心魔："</span> {ep.core.flaw}</p> }.into_any()
                                                } else { view! { <div></div> }.into_any() }}
                                                {if !ep.appearance.features.is_empty() {
                                                    view! { <p class="truncate text-[var(--text-muted)]"><span class="font-semibold text-[var(--success-color)]">"特征："</span> {ep.appearance.features}</p> }.into_any()
                                                } else { view! { <div></div> }.into_any() }}
                                            </div>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <textarea
                                                class=format!("min-h-[55px] w-full rounded-md border border-[var(--border-color)] bg-[var(--surface-subtle)] p-2 font-serif text-xs leading-relaxed text-[var(--text-secondary)] placeholder:text-[var(--text-muted)] {FOCUS}")
                                                aria-label="角色简介"
                                                placeholder="输入人物外貌、性格动机、身份背景与关系网，或点击右上角「💥 6维爆炸」进行立体拆解……"
                                                prop:value=move || profile.get()
                                                on:input=move |ev| {
                                                    profile.set(event_target_value(&ev));
                                                    schedule_save();
                                                }
                                                on:change=move |_| save_now.run(())
                                            ></textarea>
                                        }.into_any()
                                    }}
                                </div>
                            }
                        }).collect::<Vec<_>>()}
                    </div>
                }.into_any()
            } else if active_sub_tab.get() == "nebula" {
                // View 2: High-Performance Canvas 2D Nebula Graph View
                view! {
                    <CharacterGraphView
                        characters=characters
                        relations=relations
                        on_inspect_character=Callback::new(move |ch| inspecting_character.set(Some(ch)))
                    />
                }.into_any()
            } else {
                // View 3: Relations List & Creation Form
                let all_chars = characters.get();
                let all_rels = relations.get();

                let mut char_map = HashMap::new();
                for c in all_chars.iter() {
                    char_map.insert(c.id.clone(), c.name.clone());
                }

                view! {
                    <div class="space-y-4">
                        // 1. Add Relation Form
                        <div class="space-y-2.5 rounded-lg border border-[var(--border-color)] bg-[var(--surface-subtle)] p-2.5 text-xs">
                            <h3 class="text-[11px] font-bold text-[var(--text-primary)]">"➕ 建立新角色关系纽带"</h3>
                            <div class="grid grid-cols-3 gap-1.5">
                                <select
                                    class=format!("{INPUT} min-w-0 px-1.5 py-1 text-[11px] {FOCUS}")
                                    aria-label="起点角色"
                                    prop:value=move || new_from_id.get()
                                    on:change=move |ev| new_from_id.set(event_target_value(&ev))
                                >
                                    <option value="">"起点角色"</option>
                                    {all_chars.iter().map(|c| {
                                        view! { <option value=c.id.clone()>{c.name.clone()}</option> }
                                    }).collect::<Vec<_>>()}
                                </select>
                                <input
                                    type="text"
                                    class=format!("{INPUT} min-w-0 px-1.5 py-1 text-[11px] {FOCUS}")
                                    aria-label="关系名称"
                                    placeholder="关系(如:师徒/宿敌)"
                                    prop:value=move || new_rel_name.get()
                                    on:input=move |ev| new_rel_name.set(event_target_value(&ev))
                                />
                                <select
                                    class=format!("{INPUT} min-w-0 px-1.5 py-1 text-[11px] {FOCUS}")
                                    aria-label="终点角色"
                                    prop:value=move || new_to_id.get()
                                    on:change=move |ev| new_to_id.set(event_target_value(&ev))
                                >
                                    <option value="">"终点角色"</option>
                                    {all_chars.iter().map(|c| {
                                        view! { <option value=c.id.clone()>{c.name.clone()}</option> }
                                    }).collect::<Vec<_>>()}
                                </select>
                            </div>
                            <div class="flex items-center gap-1.5">
                                <input
                                    type="text"
                                    class=format!("{INPUT} min-w-0 flex-1 px-1.5 py-1 text-[11px] {FOCUS}")
                                    aria-label="关系补充说明"
                                    placeholder="关系补充说明(可选)"
                                    prop:value=move || new_desc.get()
                                    on:input=move |ev| new_desc.set(event_target_value(&ev))
                                />
                                <button type="button" class=format!("{PRIMARY_BUTTON} shrink-0") on:click=on_create_relation>
                                    "建立纽带"
                                </button>
                            </div>
                        </div>

                        // 2. Relations Detailed List
                        <div class="space-y-2">
                            <h3 class="text-xs font-bold text-[var(--text-primary)]">"已确认关系清单 (" {all_rels.len()} ")"</h3>
                            {if all_rels.is_empty() {
                                view! {
                                     <div class=format!("{EMPTY}") role="status">
                                        "暂无角色关系，请在上方表单中连接角色"
                                    </div>
                                }.into_any()
                            } else {
                                view! {
                                    <div class="space-y-1.5">
                                        {all_rels.into_iter().map(|rel| {
                                            let r_id = rel.id.clone();
                                            let from_name = char_map.get(&rel.from_char_id).cloned().unwrap_or_else(|| "未知".to_string());
                                            let to_name = char_map.get(&rel.to_char_id).cloned().unwrap_or_else(|| "未知".to_string());
                                            let rel_name = rel.relation_name.clone();
                                            let desc = rel.description.clone();

                                            view! {
                                                <div class="flex items-center justify-between gap-2 rounded-lg border border-[var(--border-color)] bg-[var(--surface-raised)] p-2 text-xs shadow-2xs">
                                                    <div class="min-w-0 flex-1">
                                                        <div class="flex min-w-0 items-center gap-1.5 font-semibold text-[var(--text-primary)]">
                                                            <span class="truncate text-[var(--accent-color)]">{from_name}</span>
                                                            <span class="shrink-0 rounded border border-[var(--border-color)] bg-[var(--accent-soft)] px-1.5 py-0.5 text-[10px] text-[var(--accent-color)]">
                                                                {rel_name}
                                                            </span>
                                                            <span aria-hidden="true" class="text-[var(--text-muted)]">"➔"</span>
                                                            <span class="truncate text-[var(--accent-color)]">{to_name}</span>
                                                        </div>
                                                        {if !desc.is_empty() {
                                                            view! {
                                                                <p class="mt-0.5 truncate text-[11px] text-[var(--text-muted)]">
                                                                    {desc}
                                                                </p>
                                                            }.into_any()
                                                        } else {
                                                            view! { <div></div> }.into_any()
                                                        }}
                                                    </div>
                                                    <button type="button" class=format!("{DANGER_BUTTON} shrink-0") title="解除此关系" aria-label="解除角色关系" on:click=move |_| on_delete_relation(r_id.clone())>
                                                        "✕"
                                                    </button>
                                                </div>
                                            }
                                        }).collect::<Vec<_>>()}
                                    </div>
                                }.into_any()
                            }}
                        </div>
                    </div>
                }.into_any()
            }}

            // 6-Dimension Exploded Modal Mount
            <CharacterExplosionModal
                app_ctx=app_ctx
                character=inspecting_character
                on_saved=Callback::new(move |_| {
                    load_characters();
                    load_relations();
                })
            />
        </div>
    }
}
