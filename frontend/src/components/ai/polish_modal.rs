use crate::components::common::modal::ModalShell;
use leptos::prelude::*;

#[component]
pub fn PolishModal<F>(
    is_open: RwSignal<bool>,
    original_text: RwSignal<String>,
    polished_text: RwSignal<String>,
    is_loading: RwSignal<bool>,
    #[prop(optional)] has_error: Option<RwSignal<bool>>,
    on_adopt: F,
) -> impl IntoView
where
    F: Fn(String) + Send + Sync + Copy + 'static,
{
    let failed = move || {
        has_error.map_or_else(
            || {
                let text = polished_text.get();
                text.starts_with("修饰请求失败:")
                    || crate::keymsg::explain_key_missing(&text).is_some()
            },
            |signal| signal.get(),
        )
    };
    view! {
        <div class="contents">
            {move || {
                if is_open.get() {
                view! {
                    <ModalShell
                        on_close=Callback::new(move |_| is_open.set(false))
                        overlay="bg-black/50 backdrop-blur-xs items-center justify-center z-50 p-3 sm:p-6"
                        aria_label="AI 修饰对比与确认".to_string()
                    >
                        <div class="surface-modal rounded-xl shadow-2xl max-w-3xl w-full border border-[var(--border-color)] overflow-hidden flex flex-col max-h-[85vh] animate-in fade-in zoom-in-95 text-[var(--text-primary)]">
                            <div class="px-4 sm:px-5 py-3.5 border-b border-[var(--border-color)] surface-subtle flex items-center justify-between gap-2">
                                <div class="flex items-center gap-2">
                                    <span class="text-[var(--warning-color)] font-bold" aria-hidden="true">"✨"</span>
                                    <h3 class="font-bold text-sm">"AI 修饰对比与确认"</h3>
                                </div>
                                <button
                                    type="button"
                                    class="text-[var(--text-muted)] hover:text-[var(--text-primary)] font-mono text-lg rounded px-2 focus-visible:outline-2 focus-visible:outline-[color:var(--focus-ring)]"
                                    aria-label="关闭修饰对比"
                                    on:click=move |_| is_open.set(false)
                                >
                                    "✕"
                                </button>
                            </div>

                            <div class="p-4 sm:p-5 flex-1 overflow-y-auto grid grid-cols-1 md:grid-cols-2 gap-4" aria-live="polite" aria-busy=move || is_loading.get()>
                                <div class="flex flex-col space-y-1.5 min-w-0">
                                    <span class="text-xs font-semibold text-[var(--text-secondary)]">"【原文草稿】"</span>
                                    <div class="flex-1 p-3 surface-subtle border border-[var(--border-color)] rounded-lg text-xs text-[var(--text-secondary)] whitespace-pre-wrap leading-relaxed select-text min-h-[150px]">
                                        {move || original_text.get()}
                                    </div>
                                </div>

                                <div class="flex flex-col space-y-1.5 min-w-0">
                                    <div class="flex items-center justify-between gap-2">
                                        <span class="text-xs font-semibold text-[var(--accent-color)]">"【AI 润色与补全结果】"</span>
                                        {move || {
                                            if is_loading.get() {
                                                view! { <span role="status" class="text-[10px] text-[var(--warning-color)]">"正在生成…"</span> }.into_any()
                                            } else if failed() {
                                                view! { <span role="status" class="text-[10px] text-[var(--danger-color)]">"生成失败，可重试"</span> }.into_any()
                                            } else {
                                                view! { <span></span> }.into_any()
                                            }
                                        }}
                                    </div>
                                    <textarea
                                        class="flex-1 w-full p-3 bg-[var(--accent-soft)] border border-[var(--border-color)] rounded-lg text-xs text-[var(--text-primary)] focus-visible:outline-2 focus-visible:outline-[color:var(--focus-ring)] leading-relaxed min-h-[150px] disabled:opacity-60"
                                        aria-label="AI 润色结果"
                                        aria-invalid=move || failed()
                                        disabled=move || is_loading.get() || failed()
                                        prop:value=move || polished_text.get()
                                        on:input=move |ev| polished_text.set(event_target_value(&ev))
                                    ></textarea>
                                </div>
                            </div>

                            <div class="px-4 sm:px-5 py-3 border-t border-[var(--border-color)] surface-subtle flex items-center justify-end gap-2.5">
                                <button
                                    type="button"
                                    class="px-3.5 py-1.5 text-xs text-[var(--text-secondary)] hover:bg-[var(--surface-raised)] rounded-md font-medium transition-colors cursor-pointer focus-visible:outline-2 focus-visible:outline-[color:var(--focus-ring)]"
                                    on:click=move |_| is_open.set(false)
                                >
                                    "放弃"
                                </button>
                                <button
                                    type="button"
                                    class="px-4 py-1.5 text-xs bg-[var(--accent-color)] hover:bg-[var(--accent-hover)] text-[var(--text-inverse)] rounded-md font-semibold shadow-xs transition-colors cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--focus-ring)] disabled:opacity-50 disabled:cursor-not-allowed"
                                    disabled=move || is_loading.get() || failed() || polished_text.get().trim().is_empty()
                                    on:click=move |_| {
                                        if is_loading.get() || failed() {
                                            return;
                                        }
                                        on_adopt(polished_text.get_untracked());
                                        is_open.set(false);
                                    }
                                >
                                    "✓ 采纳并写回"
                                </button>
                            </div>
                        </div>
                    </ModalShell>
                }.into_any()
                } else {
                    view! { <div></div> }.into_any()
                }
            }}
        </div>
    }
}
