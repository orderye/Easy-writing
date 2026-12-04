use crate::components::common::modal::ModalShell;
use crate::state::AppContext;
use crate::tauri_api::invoke_cmd;
use leptos::prelude::*;
use shared_types::{Character, ExtractionCandidate, ExtractionOutcome};

#[component]
pub fn ExtractionModal(
    app_ctx: AppContext,
    is_open: RwSignal<bool>,
    candidates: RwSignal<Vec<ExtractionCandidate>>,
    is_extracting: RwSignal<bool>,
) -> impl IntoView {
    let failure_message: RwSignal<Option<String>> = RwSignal::new(None);
    let pending_candidates = RwSignal::new(Vec::<String>::new());
    let is_accepting_all = RwSignal::new(false);
    let candidate_errors = RwSignal::new(Vec::<(String, String)>::new());

    let set_candidate_error = move |id: String, error: String| {
        candidate_errors.update(|errors| {
            errors.retain(|(candidate_id, _)| candidate_id != &id);
            errors.push((id, error));
        });
    };
    // 疑似同人提示需要把锚点 id 翻成可读的名字：先查角色，查不到再查候选池。
    let characters = RwSignal::new(Vec::<Character>::new());
    let reload_characters = move || {
        if let Some(novel) = app_ctx.current_novel.get_untracked() {
            leptos::task::spawn_local(async move {
                if let Ok(list) = invoke_cmd("list_characters")
                    .arg("novel_id", novel.id)
                    .send::<Vec<Character>>()
                    .await
                {
                    characters.set(list);
                }
            });
        }
    };
    // 打开面板时刷新一次：合并会改角色，缓存过期会把已合并的提示又显示出来。
    Effect::new(move |_| {
        if is_open.get() {
            reload_characters();
        }
    });

    let on_merge = move |candidate_id: String, target_character_id: String| {
        let cid = candidate_id.clone();
        if pending_candidates.get().contains(&cid) {
            return;
        }
        pending_candidates.update(|ids| ids.push(cid.clone()));
        failure_message.set(None);
        leptos::task::spawn_local(async move {
            let res = invoke_cmd("merge_character_candidate")
                .arg("candidate_id", cid.clone())
                .arg("target_character_id", target_character_id)
                .send_unit()
                .await;
            match res {
                Ok(()) => {
                    candidates.update(|list| list.retain(|c| c.id != cid));
                    app_ctx.lexicon_version.update(|v| *v += 1);
                    reload_characters();
                }
                Err(err) => set_candidate_error(cid.clone(), format!("合并失败：{err}")),
            }
            pending_candidates.update(|ids| ids.retain(|id| id != &cid));
        });
    };

    let on_resolve = move |candidate_id: String, action: &'static str| {
        let cid = candidate_id.clone();
        if pending_candidates.get().contains(&cid) {
            return;
        }
        pending_candidates.update(|ids| ids.push(cid.clone()));
        failure_message.set(None);
        leptos::task::spawn_local(async move {
            let res = invoke_cmd("resolve_candidate")
                .arg("candidate_id", cid.clone())
                .arg("action", action.to_string())
                .opt("custom_payload", None::<String>)
                .send_unit()
                .await;
            match res {
                Ok(()) => {
                    candidates.update(|list| list.retain(|c| c.id != cid));
                    candidate_errors.update(|errors| errors.retain(|(id, _)| id != &cid));
                    if action == "accept" {
                        app_ctx.lexicon_version.update(|v| *v += 1);
                    }
                }
                Err(err) => set_candidate_error(cid.clone(), format!("处理失败：{err}")),
            }
            pending_candidates.update(|ids| ids.retain(|id| id != &cid));
        });
    };

    let on_accept_all = move |_| {
        if is_accepting_all.get() {
            return;
        }
        let current_list = candidates.get();
        if current_list.is_empty() {
            return;
        }
        let ids: Vec<String> = current_list.iter().map(|c| c.id.clone()).collect();
        pending_candidates.update(|pending| pending.extend(ids.iter().cloned()));
        is_accepting_all.set(true);
        failure_message.set(None);
        leptos::task::spawn_local(async move {
            let mut succeeded = 0usize;
            let mut failed_ids = Vec::new();
            for c in current_list {
                let cid = c.id.clone();
                match invoke_cmd("resolve_candidate")
                    .arg("candidate_id", cid.clone())
                    .arg("action", "accept".to_string())
                    .opt("custom_payload", None::<String>)
                    .send_unit()
                    .await
                {
                    Ok(()) => {
                        succeeded += 1;
                        candidates.update(|list| list.retain(|item| item.id != cid));
                        candidate_errors.update(|errors| errors.retain(|(id, _)| id != &cid));
                    }
                    Err(err) => {
                        failed_ids.push(cid.clone());
                        set_candidate_error(cid, format!("采纳失败：{err}"));
                    }
                }
            }
            if succeeded > 0 {
                app_ctx.lexicon_version.update(|v| *v += 1);
            }
            if !failed_ids.is_empty() {
                failure_message.set(Some(format!(
                    "全部采纳部分失败：成功 {succeeded} 条，失败 {} 条；失败候选已保留，可单独重试。",
                    failed_ids.len()
                )));
            }
            pending_candidates.update(|pending| pending.retain(|id| !ids.contains(id)));
            is_accepting_all.set(false);
        });
    };

    let on_reextract = move |_| {
        if is_extracting.get() || is_accepting_all.get() || !pending_candidates.get().is_empty() {
            return;
        }
        if let (Some(novel), Some(chapter)) =
            (app_ctx.current_novel.get(), app_ctx.current_chapter.get())
        {
            let nid = novel.id;
            let cid = chapter.id;
            is_extracting.set(true);
            failure_message.set(None);
            leptos::task::spawn_local(async move {
                match invoke_cmd("trigger_chapter_extract")
                    .arg("novel_id", nid)
                    .arg("chapter_id", cid)
                    .send::<ExtractionOutcome>()
                    .await
                {
                    Ok(outcome) => {
                        if let Some(msg) = outcome.summarize() {
                            // 提炼失败必须让作者看见 —— 静默成「无新设定」
                            // 会让配置错误永久无法被发现。
                            failure_message.set(Some(msg));
                        }
                        candidates.set(outcome.candidates);
                    }
                    Err(e) => {
                        failure_message.set(Some(format!("提炼请求失败：{e}")));
                    }
                }
                is_extracting.set(false);
            });
        }
    };

    view! {
        {move || {
            if is_open.get() {
                view! {
                    <ModalShell on_close=Callback::new(move |_| is_open.set(false)) overlay="bg-black/50 backdrop-blur-xs items-center justify-center z-50 p-3 sm:p-6" aria_label="AI 自动提炼设定审核看板".to_string()>
                        <div class="surface-modal text-[var(--text-primary)] rounded-xl shadow-2xl max-w-3xl w-full border border-[var(--border-color)] overflow-hidden flex flex-col max-h-[85vh] animate-in fade-in zoom-in-95">
                            // Header
                            <div class="px-5 py-3.5 border-b border-[var(--border-color)] flex items-center justify-between surface-subtle">
                                <div class="flex items-center gap-2">
                                    <span class="text-[var(--warning-color)] font-bold">"✨"</span>
                                    <h3 class="font-bold text-sm text-[var(--text-primary)]">"AI 自动提炼设定审核看板"</h3>
                                    <span class="text-xs text-[var(--warning-color)] bg-[var(--accent-soft)] px-2 py-0.5 rounded-full font-medium border border-[var(--border-color)]">
                                        "待确认候选: " {move || candidates.get().len()} " 条"
                                    </span>
                                </div>
                                <div class="flex items-center gap-2">
                                    <button
                                        class="px-2 py-1 text-xs text-[var(--accent-color)] hover:bg-[var(--accent-soft)] rounded transition-colors cursor-pointer font-medium disabled:opacity-50 focus-visible:outline-2 focus-visible:outline-[color:var(--focus-ring)]"
                                        disabled=move || is_extracting.get()
                                        on:click=on_reextract
                                        title="重新并发调用 4 大 Agent 分析当前章节"
                                        aria-label="重新提炼当前章节"
                                    >
                                        "🔄 重新提炼"
                                    </button>
                                    <button
                                        class="text-[var(--text-muted)] hover:text-[var(--text-primary)] font-mono text-lg cursor-pointer px-1 rounded focus-visible:outline-2 focus-visible:outline-[color:var(--focus-ring)]"
                                        aria-label="关闭设定审核看板"
                                        on:click=move |_| is_open.set(false)
                                    >
                                        "✕"
                                    </button>
                                </div>
                            </div>

                            // Body
                            <div class="p-4 sm:p-5 flex-1 overflow-y-auto space-y-3" aria-live="polite" aria-busy=move || is_extracting.get() || is_accepting_all.get()>
                                {move || failure_message.get().map(|msg| {
                                    view! {
                                        <div role="alert" class="rounded-lg border border-[var(--danger-color)] bg-[var(--accent-soft)] px-4 py-3">
                                            <p class="text-xs font-semibold text-[var(--danger-color)]">
                                                "⚠ 本次提炼未完整完成"
                                            </p>
                                            <p class="text-xs text-[var(--danger-color)] mt-1 leading-relaxed">
                                                {msg}
                                            </p>
                                            <p class="text-[11px] text-[var(--text-secondary)] mt-1.5">
                                                "下方候选仅来自成功的 Agent，未完成的部分不会计入本章提炼记录，可稍后重试补齐。"
                                            </p>
                                        </div>
                                    }
                                })}
                                {move || if is_extracting.get() {
                                    view! {
                                        <div role="status" class="py-12 flex flex-col items-center justify-center text-[var(--text-secondary)] space-y-3">
                                            <div class="animate-spin text-3xl">"✨"</div>
                                            <p class="text-xs font-medium">"世界观、角色卡、剧情、大纲 4 大 Agent 正在受限并行提炼本章设定……"</p>
                                        </div>
                                    }.into_any()
                                } else if candidates.get().is_empty() {
                                    view! {
                                        <div class="py-12 text-center text-[var(--text-muted)] text-xs">
                                            "当前章节暂无可提炼的全新设定，或所有候选已完成确认。"
                                        </div>
                                    }.into_any()
                                } else {
                                    view! {
                                        <For
                                            each=move || candidates.get()
                                            key=|c| c.id.clone()
                                            children=move |cand| {
                                                let c_id = cand.id.clone();
                                                let c_id_for_accept = c_id.clone();
                                                let c_id_for_ignore = c_id.clone();
                                                let c_id_for_accept_disable = c_id.clone();
                                                let c_id_for_ignore_disable = c_id.clone();
                                                let c_id_for_errors = c_id.clone();
                                                let (kind_label, kind_class) = match cand.kind.as_str() {
                                                    "worldview" => ("世界观设定", "text-[var(--info-color)] bg-[var(--accent-soft)] border-[var(--border-color)]"),
                                                    "character" => ("角色·角色卡", "text-[var(--accent-color)] bg-[var(--accent-soft)] border-[var(--border-color)]"),
                                                    "plot" => ("剧情伏笔", "text-[var(--warning-color)] bg-[var(--accent-soft)] border-[var(--border-color)]"),
                                                    _ => ("大纲章纲", "text-[var(--success-color)] bg-[var(--accent-soft)] border-[var(--border-color)]"),
                                                };

                                                let is_create = cand.action == "create";
                                                let title_str = if !cand.title.trim().is_empty() {
                                                    cand.title.clone()
                                                } else {
                                                    "未命名条目".to_string()
                                                };
                                                // 疑似同人提示：锚点可能是角色 id，也可能是候选 id
                                                let dup_anchor = cand.possible_duplicate_of.clone();
                                                let c_id_for_merge = c_id.clone();

                                                view! {
                                                    <div class="border border-[var(--border-color)] rounded-lg p-3 surface-raised shadow-2xs space-y-2">
                                                        <div class="flex flex-wrap items-center justify-between gap-2">
                                                            <div class="flex flex-wrap items-center gap-2 min-w-0">
                                                                <span class=format!("text-xs font-bold px-2 py-0.5 rounded border {}", kind_class)>
                                                                    {kind_label}
                                                                </span>
                                                                <span class="text-xs font-bold text-[var(--text-primary)]">
                                                                    {title_str}
                                                                </span>
                                                                <span class=format!(
                                                                    "text-[10px] px-1.5 py-0.5 rounded font-medium border {}",
                                                                    if is_create {
                                                                        "text-[var(--success-color)] bg-[var(--accent-soft)] border-[var(--border-color)]"
                                                                    } else {
                                                                        "text-[var(--warning-color)] bg-[var(--accent-soft)] border-[var(--border-color)]"
                                                                    }
                                                                )>
                                                                    {if is_create { "新建条目" } else { "更新既有" }}
                                                                </span>
                                                            </div>
                                                            <div class="flex items-center gap-2">
                                                                <button
                                                                    class="px-2.5 py-1 text-xs text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-[var(--surface-subtle)] rounded transition-colors cursor-pointer disabled:opacity-50 disabled:cursor-not-allowed focus-visible:outline-2 focus-visible:outline-[color:var(--focus-ring)]"
                                                                    aria-label="忽略候选"
                                                                    disabled=move || pending_candidates.get().contains(&c_id_for_ignore_disable)
                                                                    on:click=move |_| on_resolve(c_id_for_ignore.clone(), "ignore")
                                                                >
                                                                    "忽略"
                                                                </button>
                                                                <button
                                                                    class="px-3 py-1 text-xs bg-[var(--accent-color)] hover:bg-[var(--accent-hover)] text-[var(--text-inverse)] rounded font-medium shadow-xs transition-colors cursor-pointer disabled:opacity-50 disabled:cursor-not-allowed focus-visible:outline-2 focus-visible:outline-[color:var(--focus-ring)]"
                                                                    aria-label="采纳候选"
                                                                    disabled=move || pending_candidates.get().contains(&c_id_for_accept_disable)
                                                                    on:click=move |_| on_resolve(c_id_for_accept.clone(), "accept")
                                                                >
                                                                    "✓ 采纳"
                                                                </button>
                                                            </div>
                                                        </div>

                                                        {move || {
                                                            let Some(anchor) = dup_anchor.clone() else {
                                                                return view! { <span></span> }.into_any();
                                                            };
                                                            // 先查角色（可直接合并），查不到再查候选池
                                                            if let Some(target) = characters.get().into_iter().find(|c| c.id == anchor) {
                                                                let target_id = target.id.clone();
                                                                let target_name = target.name.clone();
                                                                let merge_cid = c_id_for_merge.clone();
                                                                let c_id_for_merge_disable = c_id.clone();
                                                                let name_for_button = target_name.clone();
                                                                let name_for_aria = name_for_button.clone();
                                                                return view! {
                                                                    <div class="flex items-center gap-2 rounded-md border border-[var(--border-color)] bg-[var(--accent-soft)] px-2.5 py-1.5">
                                                                        <span class="text-[11px] text-[var(--warning-color)]">
                                                                            "疑似与已有角色「" {target_name} "」是同一人"
                                                                        </span>
                                                                        {if is_create {
                                                                            view! {
                                                                                <button
                                                                     class="ml-auto px-2 py-0.5 text-[11px] bg-[var(--warning-color)] text-[var(--text-inverse)] rounded cursor-pointer disabled:opacity-50 disabled:cursor-not-allowed focus-visible:outline-2 focus-visible:outline-[color:var(--focus-ring)]"
                                                                     title="把此名称写入该角色的别名，并把描述并入角色卡"
                                                                     aria-label=format!("合并到角色：{name_for_aria}")
                                                                     disabled=move || pending_candidates.get().contains(&c_id_for_merge_disable)
                                                                     on:click=move |_| on_merge(merge_cid.clone(), target_id.clone())
                                                                                >
                                                                                    "合并到「" {name_for_button} "」"
                                                                                </button>
                                                                            }.into_any()
                                                                        } else {
                                                                            view! {
                                                                                <span class="ml-auto text-[11px] text-[var(--warning-color)]">
                                                                                    "采纳将更新该角色"
                                                                                </span>
                                                                            }.into_any()
                                                                        }}
                                                                    </div>
                                                                }.into_any();
                                                            }
                                                            // 候选池锚点：只能提示，合并要等对方先入库
                                                            let other_name = candidates.get().into_iter()
                                                                .find(|c| c.id == anchor)
                                                                .map(|c| c.title);
                                                            if let Some(name) = other_name {
                                                                return view! {
                                                                    <div class="rounded-md border border-[var(--border-color)] bg-[var(--accent-soft)] px-2.5 py-1.5">
                                                                        <span class="text-[11px] text-[var(--warning-color)]">
                                                                            "与本批候选「" {name} "」疑似同人，建议先处理那一条"
                                                                        </span>
                                                                    </div>
                                                                }.into_any();
                                                            }
                                                            view! { <span></span> }.into_any()
                                                        }}

                                                        {move || candidate_errors.get().into_iter().find(|(id, _)| id == &c_id_for_errors).map(|(_, msg)| {
                                                            view! { <p role="alert" class="text-xs text-[var(--danger-color)]">{msg}</p> }
                                                        })}

                                                        <p class="text-xs text-[var(--text-secondary)] whitespace-pre-wrap leading-relaxed surface-subtle p-2.5 rounded border border-[var(--border-color)]">
                                                            {cand.payload.clone()}
                                                        </p>

                                                        {if !cand.evidence.is_empty() {
                                                            let ev = cand.evidence.clone();
                                                            view! {
                                                                <div class="text-[11px] text-[var(--text-muted)] italic">
                                                                    "依据原文: \"" {ev} "\""
                                                                </div>
                                                            }.into_any()
                                                        } else {
                                                            view! { <div></div> }.into_any()
                                                        }}
                                                    </div>
                                                }
                                            }
                                        />
                                    }.into_any()
                                }}
                            </div>

                            // Footer
                            <div class="px-4 sm:px-5 py-3 border-t border-[var(--border-color)] surface-subtle flex flex-wrap items-center justify-between gap-2">
                                <span class="text-xs text-[var(--text-muted)]">"采纳后将正式归档至对应设定模块；已忽略候选不再重复出现。"</span>
                                <div class="flex items-center gap-2">
                                    <button
                                        class="px-3.5 py-1.5 text-xs text-[var(--text-secondary)] hover:bg-[var(--surface-raised)] rounded-md font-medium transition-colors cursor-pointer focus-visible:outline-2 focus-visible:outline-[color:var(--focus-ring)]"
                                        on:click=move |_| is_open.set(false)
                                    >
                                        "关闭"
                                    </button>
                                    <button
                                        class="px-4 py-1.5 text-xs bg-[var(--success-color)] text-[var(--text-inverse)] rounded-md font-semibold shadow-xs transition-colors cursor-pointer disabled:opacity-50 disabled:cursor-not-allowed focus-visible:outline-2 focus-visible:outline-[color:var(--focus-ring)]"
                                        disabled=move || candidates.get().is_empty() || is_extracting.get() || is_accepting_all.get()
                                        on:click=on_accept_all
                                    >
                                        {move || if is_accepting_all.get() { "采纳中…" } else { "全部采纳" }}
                                    </button>
                                </div>
                            </div>
                        </div>
                    </ModalShell>
                }.into_any()
            } else {
                view! { <div></div> }.into_any()
            }
        }}
    }
}
