use crate::components::common::modal::ModalShell;
use leptos::prelude::*;
use shared_types::{Chapter, ConflictInfo};

/// 设定冲突裁决卡（T08）。
///
/// 与旧版相比多三件事：
///   1. 展示**判定依据**：关联设定（可定位到库内条目）、证据原句、置信度；
///   2. 「本章忽略此类提示」—— 只对当前章节生效，签名来自后端；
///   3. 置信度低于阈值的结果根本不会走到这里（后端返回 `Suppressed`），
///      所以卡片上的数字是作者真正需要裁决的那部分。
#[component]
pub fn ConflictModal<F1, F2, F3, F4>(
    is_open: RwSignal<bool>,
    conflict_info: RwSignal<Option<ConflictInfo>>,
    /// 仅用于判断「本章忽略」按钮是否可用：没有打开的章节就没有「本章」。
    chapter: RwSignal<Option<Chapter>>,
    on_update_setting_and_continue: F1,
    on_rewrite_without_conflict: F2,
    on_force_apply: F3,
    on_ignore_this_kind: F4,
) -> impl IntoView
where
    F1: Fn(String) + Send + Sync + Copy + 'static,
    F2: Fn() + Send + Sync + Copy + 'static,
    F3: Fn() + Send + Sync + Copy + 'static,
    F4: Fn() + Send + Sync + Copy + 'static,
{
    view! {
        {move || {
            if is_open.get() {
                if let Some(info) = conflict_info.get() {
                    let proposed_change = RwSignal::new(info.proposed_change.clone().unwrap_or_default());
                    let related = info.related_settings.clone();
                    let has_related = !related.is_empty();
                    let evidence = info.evidence.trim().to_string();
                    let confidence = info.confidence;
                    let can_ignore = !info.ignore_signature.trim().is_empty();
                    let ignore_label = info.ignore_label.clone();
                    let confidence_label = match confidence {
                        Some(c) => format!("{:.0}%", (c * 100.0).clamp(0.0, 100.0)),
                        None => "模型未给出置信度".to_string(),
                    };
                    let confidence_width = confidence
                        .map(|c| format!("width: {:.0}%", (c * 100.0).clamp(0.0, 100.0)))
                        .unwrap_or_else(|| "width: 0%".to_string());

                    view! {
                        <ModalShell on_close=Callback::new(move |_| is_open.set(false)) overlay="bg-black/50 backdrop-blur-xs items-center justify-center z-50 p-3 sm:p-6" aria_label="设定冲突警告".to_string()>
                            <div class="surface-modal text-[var(--text-primary)] rounded-xl shadow-2xl max-w-2xl w-full border border-[var(--danger-color)] overflow-hidden flex flex-col max-h-[85vh] animate-in fade-in zoom-in-95">
                                // Warning Header
                                <div class="px-5 py-3.5 bg-[var(--accent-soft)] border-b border-[var(--danger-color)] flex items-center justify-between">
                                    <div class="flex items-center gap-2 text-[var(--danger-color)]">
                                        <span class="text-lg">"⚠️"</span>
                                        <h3 class="font-bold text-sm">"设定冲突警告（Strict Consistency Check）"</h3>
                                    </div>
                                    <button
                                        class="text-[var(--text-muted)] hover:text-[var(--text-primary)] font-mono text-lg rounded px-1 focus-visible:outline-2 focus-visible:outline-[color:var(--focus-ring)]"
                                        aria-label="关闭冲突警告"
                                        on:click=move |_| is_open.set(false)
                                    >
                                        "✕"
                                    </button>
                                </div>

                                // Body
                                <div class="p-5 space-y-4 overflow-y-auto text-xs text-[var(--text-secondary)]">
                                    <div>
                                        <span class="font-bold text-[var(--text-primary)] block mb-1">"【冲突核心点】"</span>
                                        <p class="p-2.5 bg-[var(--accent-soft)] border border-[var(--danger-color)] rounded-lg text-[var(--danger-color)]">
                                            {info.conflict_point.clone()}
                                        </p>
                                    </div>

                                    <div>
                                        <span class="font-bold text-[var(--text-primary)] block mb-1">"【关联设定】"</span>
                                        <div class="flex flex-wrap gap-1.5">
                                            {if has_related {
                                                related
                                                    .into_iter()
                                                    .map(|r| {
                                                        let label = match r.entity_type.as_str() {
                                                            "worldview" => "世界观",
                                                            "character" => "角色",
                                                            "plot" => "剧情",
                                                            _ => "设定",
                                                        };
                                                        view! {
                                                            <span
                                                                class="inline-flex items-center gap-1 px-2 py-1 rounded-md surface-subtle border border-[var(--border-color)] text-[var(--text-secondary)]"
                                                                title=format!("{}#{}", r.entity_type, r.id)
                                                            >
                                                                <span class="text-[10px] text-[var(--text-muted)]">{label}</span>
                                                                <span class="font-semibold">{r.title.clone()}</span>
                                                            </span>
                                                        }
                                                    })
                                                    .collect_view()
                                                    .into_any()
                                            } else {
                                                view! {
                                                    <span class="text-[var(--text-muted)]">
                                                        {format!("{} · {}（未能定位到具体条目）", info.setting_module, info.setting_title)}
                                                    </span>
                                                }
                                                    .into_any()
                                            }}
                                        </div>
                                    </div>

                                    <div>
                                        <span class="font-bold text-[var(--text-primary)] block mb-1">"【证据】"</span>
                                        <p class="p-2.5 bg-[var(--accent-soft)] border border-[var(--warning-color)] rounded-lg text-[var(--warning-color)] leading-relaxed whitespace-pre-wrap">
                                            {if evidence.is_empty() {
                                                "（模型未摘录引用原句，请结合下方原因判断）".to_string()
                                            } else {
                                                evidence.clone()
                                            }}
                                        </p>
                                    </div>

                                    <div>
                                        <div class="flex items-center justify-between mb-1">
                                            <span class="font-bold text-[var(--text-primary)]">"【置信度】"</span>
                                            <span class="font-mono text-[var(--text-secondary)]">{confidence_label}</span>
                                        </div>
                                        <div class="h-1.5 w-full bg-[var(--accent-soft)] rounded-full overflow-hidden">
                                            <div class="h-full bg-[var(--danger-color)] rounded-full" style=confidence_width></div>
                                        </div>
                                    </div>

                                    <div>
                                        <span class="font-bold text-[var(--text-primary)] block mb-1">"【判定依据与冲突原因】"</span>
                                        <p class="p-2.5 surface-subtle border border-[var(--border-color)] rounded-lg text-[var(--text-secondary)] leading-relaxed">
                                            {info.reason.clone()}
                                        </p>
                                    </div>

                                    <div>
                                        <span class="font-bold text-[var(--accent-color)] block mb-1">"【AI 建议的设定改动方案（可直接编辑）】"</span>
                                        <textarea
                                            class="w-full p-2.5 bg-[var(--accent-soft)] border border-[var(--border-color)] rounded-lg focus-visible:outline-2 focus-visible:outline-[color:var(--focus-ring)] min-h-[70px]"
                                            aria-label="AI 建议的设定改动方案"
                                            prop:value=move || proposed_change.get()
                                            on:input=move |ev| proposed_change.set(event_target_value(&ev))
                                        ></textarea>
                                    </div>
                                </div>

                                // Choices footer
                                <div class="px-5 py-3 border-t border-[var(--border-color)] surface-subtle flex flex-wrap items-center justify-end gap-2.5">
                                    <button
                                        class="px-3 py-1.5 text-xs text-[var(--text-secondary)] hover:bg-[var(--accent-soft)] rounded-md font-medium transition-colors focus-visible:outline-2 focus-visible:outline-[color:var(--focus-ring)]"
                                        on:click=move |_| is_open.set(false)
                                    >
                                        "放弃写入"
                                    </button>
                                    <button
                                        class="px-3 py-1.5 text-xs bg-[var(--accent-soft)] hover:bg-[var(--surface-raised)] text-[var(--warning-color)] rounded-md font-semibold transition-colors focus-visible:outline-2 focus-visible:outline-[color:var(--focus-ring)]"
                                        on:click=move |_| {
                                            on_rewrite_without_conflict();
                                            is_open.set(false);
                                        }
                                    >
                                        "换一种不冲突写法"
                                    </button>
                                    <button
                                        class="px-3 py-1.5 text-xs bg-[var(--accent-soft)] hover:bg-[var(--surface-raised)] text-[var(--text-primary)] rounded-md font-semibold transition-colors focus-visible:outline-2 focus-visible:outline-[color:var(--focus-ring)]"
                                        title="忽略冲突警告，保留既有设定不变，直接将生成的文字插入正文"
                                        on:click=move |_| {
                                            on_force_apply();
                                            is_open.set(false);
                                        }
                                    >
                                        "忽略警告并写入正文"
                                    </button>
                                    {move || {
                                        if can_ignore && chapter.get().is_some() {
                                            let title = format!("本章不再提示：{}", ignore_label);
                                            view! {
                                                <button
                                                    class="px-3 py-1.5 text-xs surface-modal text-[var(--text-primary)] border border-[var(--border-strong)] hover:bg-[var(--surface-subtle)] text-[var(--text-secondary)] rounded-md font-semibold transition-colors focus-visible:outline-2 focus-visible:outline-[color:var(--focus-ring)]"
                                                    title=title
                                                    on:click=move |_| {
                                                        on_ignore_this_kind();
                                                        is_open.set(false);
                                                    }
                                                >
                                                    "本章忽略此类提示"
                                                </button>
                                            }
                                                .into_any()
                                        } else {
                                            view! { <span></span> }.into_any()
                                        }
                                    }}
                                    <button
                                        class="px-3.5 py-1.5 text-xs bg-[var(--accent-color)] hover:bg-[var(--accent-hover)] text-[var(--text-inverse)] rounded-md font-semibold shadow-xs transition-colors focus-visible:outline-2 focus-visible:outline-[color:var(--focus-ring)]"
                                        on:click=move |_| {
                                            on_update_setting_and_continue(proposed_change.get());
                                            is_open.set(false);
                                        }
                                    >
                                        "修改设定后写入正文"
                                    </button>
                                </div>
                            </div>
                        </ModalShell>
                    }.into_any()
                } else {
                    view! { <div></div> }.into_any()
                }
            } else {
                view! { <div></div> }.into_any()
            }
        }}
    }
}