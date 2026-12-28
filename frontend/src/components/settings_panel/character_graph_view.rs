use crate::bridge::graph;
use leptos::prelude::*;
use shared_types::{Character, CharacterRelation, ExplodedProfile, GraphLinkDto, GraphNodeDto};
use wasm_bindgen::prelude::*;

type GraphClickListener = Option<(web_sys::Window, Closure<dyn FnMut(web_sys::CustomEvent)>)>;

#[component]
pub fn CharacterGraphView(
    characters: RwSignal<Vec<Character>>,
    relations: RwSignal<Vec<CharacterRelation>>,
    on_inspect_character: Callback<Character>,
) -> impl IntoView {
    let canvas_id = "character-nebula-canvas";
    let is_fullscreen = RwSignal::new(false);
    let active_node_id = RwSignal::new(String::new());
    let search_query = RwSignal::new(String::new());

    let listener_handle: StoredValue<GraphClickListener, LocalStorage> =
        StoredValue::new_local(None);

    // Mount canvas once DOM is ready
    Effect::new(move |_| {
        let mounted = graph::mount(canvas_id, "{}");
        if mounted {
            if let Some(window) = web_sys::window() {
                let closure = Closure::wrap(Box::new(move |event: web_sys::CustomEvent| {
                    if let Ok(detail) = js_sys::Reflect::get(&event.detail(), &JsValue::from_str("nodeId")) {
                        if let Some(id_str) = detail.as_string() {
                            active_node_id.set(id_str);
                        }
                    }
                }) as Box<dyn FnMut(_)>);

                let _ = window.add_event_listener_with_callback(
                    "character-graph-node-click",
                    closure.as_ref().unchecked_ref(),
                );
                listener_handle.set_value(Some((window, closure)));
            }
        }
    });

    on_cleanup(move || {
        graph::destroy(canvas_id);
        listener_handle.update_value(|slot| {
            if let Some((window, closure)) = slot.take() {
                let _ = window.remove_event_listener_with_callback(
                    "character-graph-node-click",
                    closure.as_ref().unchecked_ref(),
                );
            }
        });
    });

    // Sync data into Canvas Bridge when characters or relations change
    Effect::new(move |_| {
        let chars = characters.get();
        let rels = relations.get();
        let cur_active = active_node_id.get_untracked();

        if chars.is_empty() {
            return;
        }

        let nodes: Vec<GraphNodeDto> = chars
            .iter()
            .map(|c| {
                let ep = ExplodedProfile::parse_from_str(&c.profile);
                GraphNodeDto {
                    id: c.id.clone(),
                    name: c.name.clone(),
                    faction: if ep.faction.is_empty() { "默认阵营".to_string() } else { ep.faction },
                    importance: ep.importance,
                    summary: if !ep.core.desire.is_empty() {
                        ep.core.desire
                    } else {
                        ep.raw_notes.chars().take(40).collect()
                    },
                }
            })
            .collect();

        let links: Vec<GraphLinkDto> = rels
            .iter()
            .map(|r| GraphLinkDto {
                id: r.id.clone(),
                source: r.from_char_id.clone(),
                target: r.to_char_id.clone(),
                relation_name: r.relation_name.clone(),
                description: r.description.clone(),
            })
            .collect();

        let nodes_json = serde_json::to_string(&nodes).unwrap_or_default();
        let links_json = serde_json::to_string(&links).unwrap_or_default();
        let active_id = if cur_active.is_empty() {
            chars.first().map(|c| c.id.clone()).unwrap_or_default()
        } else {
            cur_active
        };

        let _ = graph::setData(canvas_id, &nodes_json, &links_json, &active_id);
    });

    let on_zoom_in = move |_| graph::zoomIn(canvas_id);
    let on_zoom_out = move |_| graph::zoomOut(canvas_id);
    let on_reset_view = move |_| graph::resetView(canvas_id);

    let on_select_character = move |cid: String| {
        active_node_id.set(cid.clone());
        graph::setActiveNode(canvas_id, &cid);
    };

    let on_open_active_character_modal = move |_| {
        let aid = active_node_id.get();
        if let Some(found) = characters.get().iter().find(|c| c.id == aid).cloned() {
            on_inspect_character.run(found);
        }
    };

    let active_character = move || {
        let aid = active_node_id.get();
        characters.get().into_iter().find(|c| c.id == aid)
    };

    view! {
        <div class=move || {
            format!(
                "flex flex-col bg-[var(--folio-editor-bg)] border border-[var(--border-color)] rounded-xl overflow-hidden shadow-xl transition-all relative {}",
                if is_fullscreen.get() { "fixed inset-3 z-50 shadow-2xl" } else { "w-full h-[520px]" }
            )
        }>
            // Canvas Toolbar
            <div class="px-4 py-2.5 bg-[var(--folio-chrome-bg)] border-b border-[var(--border-color)] flex items-center justify-between text-xs backdrop-blur-md z-10">
                <div class="flex items-center gap-3">
                    <div class="flex items-center gap-1.5 font-semibold text-[var(--text-primary)]">
                        <span class="text-sm text-[var(--folio-amber-fg)]">"✦"</span>
                        <span>"星云拓扑爆炸图"</span>
                    </div>

                    // Quick Search
                    <div class="relative w-44">
                        <input
                            type="text"
                            placeholder="定位角色并引爆..."
                            class="w-full bg-[var(--folio-card-bg)] border border-[var(--border-color)] rounded-full px-3 py-0.5 text-[11px] text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:outline-hidden focus:border-[var(--accent-color)]"
                            prop:value=move || search_query.get()
                            on:input=move |ev| search_query.set(event_target_value(&ev))
                        />
                        {move || {
                            let q = search_query.get().trim().to_lowercase();
                            if q.is_empty() { return view! { <div></div> }.into_any(); }
                            let matches: Vec<_> = characters.get().into_iter().filter(|c| c.name.to_lowercase().contains(&q)).collect();
                            if matches.is_empty() { return view! { <div></div> }.into_any(); }
                            view! {
                                <div class="absolute left-0 top-full mt-1 w-full bg-[var(--surface-modal)] border border-[var(--border-color)] rounded-xl shadow-lg py-1 z-20 max-h-36 overflow-y-auto backdrop-blur-md">
                                    {matches.into_iter().map(|ch| {
                                        let cid = ch.id.clone();
                                        let cname = ch.name.clone();
                                        view! {
                                            <div
                                                class="px-2.5 py-1 text-[11px] text-[var(--text-primary)] hover:bg-[var(--surface-subtle)] cursor-pointer flex items-center justify-between"
                                                on:click=move |_| {
                                                    on_select_character(cid.clone());
                                                    search_query.set(String::new());
                                                }
                                            >
                                                <span>{cname}</span>
                                                <span class="text-[10px] text-[var(--folio-amber-fg)]">"聚焦 →"</span>
                                            </div>
                                        }
                                    }).collect::<Vec<_>>()}
                                </div>
                            }.into_any()
                        }}
                    </div>
                </div>

                // Legend & Controls
                <div class="flex items-center gap-2">
                    <div class="hidden md:flex items-center gap-2.5 text-[10px] text-[var(--text-muted)] border-r border-[var(--border-color)] pr-3">
                        <span class="flex items-center gap-1"><span class="w-2 h-2 rounded-full bg-[var(--warning-color)]"></span>"主角团"</span>
                        <span class="flex items-center gap-1"><span class="w-2 h-2 rounded-full bg-[var(--success-color)]"></span>"宗门同盟"</span>
                        <span class="flex items-center gap-1"><span class="w-2 h-2 rounded-full bg-[var(--danger-color)]"></span>"宿敌对立"</span>
                        <span class="flex items-center gap-1"><span class="w-2 h-2 rounded-full bg-[var(--info-color)]"></span>"中立神秘"</span>
                    </div>

                    <div class="flex items-center bg-[var(--folio-card-bg)] border border-[var(--border-color)] rounded-full p-0.5">
                        <button
                            class="px-2 py-0.5 text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--surface-subtle)] rounded-full cursor-pointer"
                            title="放大"
                            on:click=on_zoom_in
                        >
                            "+"
                        </button>
                        <button
                            class="px-2 py-0.5 text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--surface-subtle)] rounded-full cursor-pointer"
                            title="缩小"
                            on:click=on_zoom_out
                        >
                            "−"
                        </button>
                        <button
                            class="px-2 py-0.5 text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--surface-subtle)] rounded-full cursor-pointer"
                            title="居中重置"
                            on:click=on_reset_view
                        >
                            "◎"
                        </button>
                    </div>

                    <button
                        class="folio-pill-btn h-7 px-3 text-[11px] font-medium"
                        on:click=move |_| is_fullscreen.set(!is_fullscreen.get())
                    >
                        {move || if is_fullscreen.get() { "退出全屏" } else { "全屏星图" }}
                    </button>
                </div>
            </div>

            // Main Canvas Rendering Area
            <div class="flex-1 w-full h-full relative cursor-grab active:cursor-grabbing">
                <canvas id=canvas_id class="w-full h-full block"></canvas>

                // Bottom Overlay: Current Active Character Inspector Card
                {move || if let Some(ch) = active_character() {
                    let ep = ExplodedProfile::parse_from_str(&ch.profile);
                    let ch_name = ch.name.clone();
                    let desire = if !ep.core.desire.is_empty() { ep.core.desire } else { "尚未设定渴望".to_string() };
                    let flaw = if !ep.core.flaw.is_empty() { ep.core.flaw } else { "尚未设定心魔".to_string() };

                    view! {
                        <div class="absolute left-4 bottom-4 max-w-sm bg-[var(--surface-modal)] border border-[var(--border-color)] rounded-xl p-3 shadow-2xl backdrop-blur-md text-xs space-y-1.5 z-20 animate-in fade-in slide-in-from-bottom-2">
                            <div class="flex items-center justify-between gap-3">
                                <div class="flex items-center gap-1.5">
                                    <span class="text-[var(--folio-amber-fg)] font-extrabold text-sm">"★"</span>
                                    <span class="font-bold text-[var(--text-primary)] text-sm">{ch_name}</span>
                                    <span class="folio-amber-chip h-5 px-2 text-[10px]" data-active="true">
                                        {ep.faction}
                                    </span>
                                </div>
                                <button
                                    class="text-[11px] text-[var(--folio-amber-fg)] hover:opacity-80 font-semibold cursor-pointer underline flex items-center gap-0.5"
                                    on:click=on_open_active_character_modal
                                >
                                    "6维全息拆解 →"
                                </button>
                            </div>
                            <div class="text-[11px] text-[var(--text-secondary)] space-y-0.5 leading-relaxed">
                                <p class="truncate"><span class="text-[var(--folio-amber-fg)] font-medium">"欲求："</span> {desire}</p>
                                <p class="truncate"><span class="text-[var(--danger-color)] font-medium">"心魔："</span> {flaw}</p>
                            </div>
                        </div>
                    }.into_any()
                } else {
                    view! { <div></div> }.into_any()
                }}
            </div>
        </div>
    }
}
