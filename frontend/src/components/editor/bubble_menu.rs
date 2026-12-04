use crate::bridge::tiptap;
use crate::components::ai::polish_modal::PolishModal;
use crate::state::AppContext;
use crate::tauri_api::invoke_cmd;
use leptos::prelude::*;
use serde::Deserialize;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

const BUBBLE_GAP: f64 = 8.0;
const BUBBLE_MARGIN: f64 = 10.0;
const BUBBLE_HEIGHT: f64 = 40.0;
const BUBBLE_WIDTH: f64 = 320.0;

#[derive(Deserialize)]
struct SelectionCoords {
    top: f64,
    bottom: f64,
    left: f64,
}

fn viewport_size() -> (f64, f64) {
    let window = web_sys::window().expect("browser window");
    (
        window
            .inner_width()
            .ok()
            .and_then(|value| value.as_f64())
            .unwrap_or(1024.0),
        window
            .inner_height()
            .ok()
            .and_then(|value| value.as_f64())
            .unwrap_or(768.0),
    )
}

fn bubble_position(top: f64, left: f64, width: f64, height: f64) -> (f64, f64) {
    let (viewport_width, viewport_height) = viewport_size();
    let max_left = (viewport_width - width - BUBBLE_MARGIN).max(BUBBLE_MARGIN);
    let clamped_top = top
        .max(BUBBLE_MARGIN)
        .min((viewport_height - height - BUBBLE_MARGIN).max(BUBBLE_MARGIN));
    (clamped_top, left.max(BUBBLE_MARGIN).min(max_left))
}

#[component]
pub fn BubbleMenu(app_ctx: AppContext) -> impl IntoView {
    let is_visible = RwSignal::new(false);
    let top_pos = RwSignal::new(0.0);
    let left_pos = RwSignal::new(0.0);
    let selected_text = RwSignal::new(String::new());
    let menu_ref = NodeRef::<leptos::html::Div>::new();

    // Polish modal state
    let is_modal_open = RwSignal::new(false);
    let polished_text = RwSignal::new(String::new());
    let is_loading = RwSignal::new(false);
    let original_cached = RwSignal::new(String::new());

    // Register selection callback once editor is mounted
    Effect::new(move |_| {
        if app_ctx.is_editor_mounted.get() {
            let cb = Closure::wrap(Box::new(move || {
                let text = tiptap::get_selection_text().unwrap_or_default();
                let coords_json = tiptap::get_selection_coords();

                if !text.trim().is_empty() {
                    if let Some(json_str) = coords_json {
                        if let Ok(c) = serde_json::from_str::<SelectionCoords>(&json_str) {
                            selected_text.set(text);
                            let above = c.top - BUBBLE_HEIGHT - BUBBLE_GAP;
                            let top = if above >= BUBBLE_MARGIN {
                                above
                            } else {
                                c.bottom + BUBBLE_GAP
                            };
                            let (top, left) = bubble_position(
                                top,
                                c.left - BUBBLE_WIDTH / 2.0,
                                BUBBLE_WIDTH,
                                BUBBLE_HEIGHT,
                            );
                            top_pos.set(top);
                            left_pos.set(left);
                            is_visible.set(true);
                            return;
                        }
                    }
                }
                is_visible.set(false);
            }) as Box<dyn FnMut()>);

            tiptap::on_selection_update(cb.as_ref().unchecked_ref());
            cb.forget();
        }
    });

    Effect::new(move |_| {
        if is_visible.get() && !is_modal_open.get() {
            if let Some(menu) = menu_ref.get() {
                let current_top = top_pos.get();
                let current_left = left_pos.get();
                let (top, left) = bubble_position(
                    current_top,
                    current_left,
                    menu.offset_width() as f64,
                    menu.offset_height() as f64,
                );
                if (top - current_top).abs() > 0.5 {
                    top_pos.set(top);
                }
                if (left - current_left).abs() > 0.5 {
                    left_pos.set(left);
                }
            }
        }
    });

    let run_action = move |action_key: &'static str| {
        let text = selected_text.get();
        if text.trim().is_empty() {
            return;
        }

        original_cached.set(text.clone());
        polished_text.set(String::new());
        is_loading.set(true);
        is_modal_open.set(true);
        is_visible.set(false);

        leptos::task::spawn_local(async move {
            let res = invoke_cmd("ai_polish")
                .arg("module_key", action_key.to_string())
                .arg("current_content", text)
                .send::<String>()
                .await;

            is_loading.set(false);
            match res {
                Ok(out) => {
                    polished_text.set(out);
                }
                Err(err) => {
                    polished_text.set(format!("AI 处理失败: {}", err));
                }
            }
        });
    };

    let on_adopt = move |new_text: String| {
        tiptap::replace_selection(&new_text);
        app_ctx.mark_editor_dirty();
    };

    let bubble_view = move || {
                view! {
                    <div
                        node_ref=menu_ref
                        class="fixed z-40 max-w-[calc(100vw-20px)] surface-raised border border-[var(--border-color)] shadow-xl rounded-lg px-1.5 py-1 flex items-center gap-1 text-xs select-none animate-in fade-in zoom-in-95"
                        style=move || format!("top: {}px; left: {}px;", top_pos.get(), left_pos.get())
                        role="toolbar"
                        aria-label="选中文字 AI 操作"
                    >
                        <button
                            type="button"
                            class="h-8 px-2 hover:bg-[var(--surface-subtle)] rounded text-[var(--text-primary)] font-medium flex items-center gap-1 transition-colors cursor-pointer"
                            aria-label="润色选中文字"
                            title="润色选中文字"
                            on:mousedown=move |ev| ev.prevent_default()
                            on:click=move |_| run_action("selection_polish")
                        >
                            <span class="text-[var(--warning-color)]" aria-hidden="true">"✨"</span>
                            <span>"润色"</span>
                        </button>
                        <button
                            type="button"
                            class="h-8 px-2 hover:bg-[var(--surface-subtle)] rounded text-[var(--text-primary)] font-medium flex items-center gap-1 transition-colors cursor-pointer"
                            aria-label="扩写选中文字"
                            title="丰富细节与氛围"
                            on:mousedown=move |ev| ev.prevent_default()
                            on:click=move |_| run_action("selection_expand")
                        >
                            <span class="text-[var(--info-color)]" aria-hidden="true">"➕"</span>
                            <span>"扩写"</span>
                        </button>
                        <button
                            type="button"
                            class="h-8 px-2 hover:bg-[var(--surface-subtle)] rounded text-[var(--text-primary)] font-medium flex items-center gap-1 transition-colors cursor-pointer"
                            aria-label="缩写选中文字"
                            title="精炼骨干去除冗余"
                            on:mousedown=move |ev| ev.prevent_default()
                            on:click=move |_| run_action("selection_compress")
                        >
                            <span class="text-[var(--success-color)]" aria-hidden="true">"➖"</span>
                            <span>"缩写"</span>
                        </button>
                        <button
                            type="button"
                            class="h-8 px-2 hover:bg-[var(--surface-subtle)] rounded text-[var(--text-primary)] font-medium flex items-center gap-1 transition-colors cursor-pointer"
                            aria-label="续写选中文字"
                            title="根据语境承接续写"
                            on:mousedown=move |ev| ev.prevent_default()
                            on:click=move |_| run_action("selection_continue")
                        >
                            <span class="text-[var(--accent-color)]" aria-hidden="true">"➡️"</span>
                            <span>"续写"</span>
                        </button>
                    </div>
                }.into_any()
    };

    view! {
        <div>
            // Floating bubble pill
            <Show when=move || is_visible.get() && !is_modal_open.get()>
                {bubble_view()}
            </Show>

            // Diff comparison modal for selection actions
            <PolishModal
                is_open=is_modal_open
                original_text=original_cached
                polished_text=polished_text
                is_loading=is_loading
                on_adopt=on_adopt
            />
        </div>
    }
}
