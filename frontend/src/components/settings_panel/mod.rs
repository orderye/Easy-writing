pub mod character_explosion_modal;
pub mod character_graph_view;
pub mod characters;
pub mod foreshadow_board;
pub mod lexicon;
pub mod loaders;
pub mod outline;
pub mod plot_lines;
pub mod setting_changes_modal;
pub mod trash_modal;
pub mod worldview;

use crate::components::layout::panel_toggle::LeftToggle;
use crate::components::settings_panel::characters::CharactersView;
use crate::components::settings_panel::foreshadow_board::ForeshadowBoardView;
use crate::components::settings_panel::lexicon::LexiconView;
use crate::components::settings_panel::outline::OutlineView;
use crate::components::settings_panel::plot_lines::PlotLinesView;
use crate::components::settings_panel::worldview::WorldviewView;
use crate::state::AppContext;
use crate::tauri_api::invoke_cmd;
use leptos::prelude::*;

#[component]
pub fn SettingsPanel(app_ctx: AppContext) -> impl IntoView {
    let novel_title = move || {
        app_ctx
            .current_novel
            .get()
            .map(|n| n.title)
            .unwrap_or_else(|| "未命名作品".to_string())
    };

    let active_tab = move || app_ctx.active_settings_tab.get();

    let on_update_title = move |ev: web_sys::Event| {
        let val = event_target_value(&ev);
        if let Some(mut novel) = app_ctx.current_novel.get() {
            novel.title = val.clone();
            app_ctx.current_novel.set(Some(novel.clone()));
            leptos::task::spawn_local(async move {
                let _ = invoke_cmd("update_novel")
                    .arg("id", novel.id)
                    .arg("title", val)
                    .arg("synopsis", novel.synopsis)
                    .send_unit()
                    .await;
            });
        }
    };

    const FOCUS: &str =
        "focus:outline-none focus-visible:ring-2 focus-visible:ring-[var(--accent-color)]";
    const TOOL_BUTTON: &str = "flex min-w-0 items-center justify-center gap-1 rounded-md border border-[var(--border-color)] bg-[var(--surface-raised)] px-1.5 py-1 text-[11px] font-medium text-[var(--text-secondary)] transition-colors hover:bg-[var(--surface-subtle)] hover:text-[var(--text-primary)] cursor-pointer";

    view! {
        <aside
            aria-label="设定面板"
            data-open=move || (app_ctx.left_panel_open.get() && !app_ctx.is_focus_mode.get()).to_string()
            class=move || {
                format!(
                    "h-full max-w-full min-w-0 surface-panel border-r border-[var(--border-color)] flex flex-col panel-transition select-none shrink-0 overflow-hidden {}",
                    if app_ctx.left_panel_open.get() && !app_ctx.is_focus_mode.get() { "w-72" } else { "w-0 border-none" }
                )
            }
        >
            // Header with novel title and collapse button
            <div class="flex h-11 min-h-11 shrink-0 items-center justify-between gap-2 border-b border-[var(--border-color)] px-3">
                <input
                    type="text"
                    aria-label="作品名称"
                    class=format!("min-w-0 w-44 truncate rounded-md bg-transparent px-1.5 py-1 text-sm font-bold text-[var(--text-primary)] transition-colors hover:bg-[var(--surface-subtle)] focus:bg-[var(--surface-raised)] {FOCUS}")
                    title="点击修改作品名称"
                    prop:value=novel_title
                    on:change=on_update_title
                />
                <div class="shrink-0">
                    <LeftToggle is_open=app_ctx.left_panel_open />
                </div>
            </div>

            // Six Settings Tabs（表驱动：新增 tab 只改这一处）
            <nav
                role="tablist"
                aria-label="设定模块"
                class="grid shrink-0 grid-cols-6 gap-0.5 border-b border-[var(--border-color)] bg-[var(--surface-subtle)] p-1 text-center text-xs font-medium"
            >
                {move || {
                    const TABS: [(&str, &str, &str); 6] = [
                        ("worldview", "设定", ""),
                        ("character", "角色", ""),
                        ("plot", "剧情", ""),
                        ("foreshadow", "伏笔", ""),
                        ("outline", "大纲", ""),
                        ("lexicon", "词库", "词库自动补全管理"),
                    ];
                    TABS
                        .iter()
                        .map(|(key, label, title)| {
                            let key = *key;
                            let title: Option<&'static str> =
                                if title.is_empty() { None } else { Some(*title) };
                            view! {
                                <button
                                    type="button"
                                    role="tab"
                                    id=move || format!("settings-tab-{key}")
                                    aria-controls="settings-panel-content"
                                    aria-selected=move || (app_ctx.active_settings_tab.get() == key).to_string()
                                    class=move || {
                                        format!(
                                            "min-w-0 rounded-md border-b-2 px-0.5 py-2 transition-colors cursor-pointer {} {}",
                                            if app_ctx.active_settings_tab.get() == key {
                                                "border-[var(--accent-color)] bg-[var(--accent-soft)] text-[var(--text-primary)] font-semibold"
                                            } else {
                                                "border-transparent text-[var(--text-secondary)] hover:bg-[var(--surface-raised)] hover:text-[var(--text-primary)]"
                                            },
                                            FOCUS,
                                        )
                                    }
                                    title=title
                                    on:click=move |_| app_ctx.active_settings_tab.set(key.to_string())
                                >
                                    {*label}
                                </button>
                            }
                        })
                        .collect::<Vec<_>>()
                }}
            </nav>

            // Settings Search Bar
            <div class="shrink-0 border-b border-[var(--border-color)] bg-[var(--surface-panel)] px-3 py-2">
                <div class="relative flex min-w-0 items-center">
                    <span aria-hidden="true" class="pointer-events-none absolute left-2.5 text-xs text-[var(--text-muted)]">"🔍"</span>
                    <input
                        type="search"
                        aria-label="搜索设定、角色、剧情"
                        class=format!("min-w-0 w-full rounded-md border border-[var(--border-color)] bg-[var(--surface-raised)] py-1.5 pl-7 pr-7 text-xs text-[var(--text-primary)] placeholder:text-[var(--text-muted)] {FOCUS}")
                        placeholder="搜索设定、角色、剧情..."
                        prop:value=move || app_ctx.settings_search_query.get()
                        on:input=move |ev| app_ctx.settings_search_query.set(event_target_value(&ev))
                    />
                    {move || {
                        if !app_ctx.settings_search_query.get().is_empty() {
                            view! {
                                <button
                                    type="button"
                                    aria-label="清空搜索"
                                    class=format!("absolute right-1.5 rounded p-0.5 text-xs text-[var(--text-muted)] transition-colors hover:bg-[var(--surface-subtle)] hover:text-[var(--text-primary)] cursor-pointer {FOCUS}")
                                    on:click=move |_| app_ctx.settings_search_query.set(String::new())
                                >
                                    "✕"
                                </button>
                            }.into_any()
                        } else {
                            view! { <span></span> }.into_any()
                        }
                    }}
                </div>
            </div>

            // Active Tab Content
            <div
                id="settings-panel-content"
                role="tabpanel"
                aria-labelledby=move || format!("settings-tab-{}", active_tab())
                class="flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden bg-[var(--surface-panel)]"
            >
                {move || match active_tab().as_str() {
                    "character" => view! { <CharactersView app_ctx=app_ctx /> }.into_any(),
                    "plot" => view! { <PlotLinesView app_ctx=app_ctx /> }.into_any(),
                    "foreshadow" => view! { <ForeshadowBoardView app_ctx=app_ctx /> }.into_any(),
                    "outline" => view! { <OutlineView app_ctx=app_ctx /> }.into_any(),
                    "lexicon" => view! { <LexiconView app_ctx=app_ctx /> }.into_any(),
                    _ => view! { <WorldviewView app_ctx=app_ctx /> }.into_any(),
                }}
            </div>

            // Footer Settings, Management Tools & Quick Theme Toggle
            <div class="flex shrink-0 flex-col gap-1 border-t border-[var(--border-color)] bg-[var(--surface-panel)] px-2 py-1.5 text-xs select-none">
                // Row 1: Action Tools
                <div class="grid grid-cols-3 gap-1" aria-label="作品工具">
                    <button
                        type="button"
                        aria-label="打开系统设置"
                        class=format!("{TOOL_BUTTON} {FOCUS}")
                        title="打开系统设置 (模型接口、WebDAV 等)"
                        on:click=move |_| app_ctx.is_config_open.set(true)
                    >
                        <span aria-hidden="true">"⚙️"</span>
                        <span class="truncate">"设置"</span>
                    </button>
                    <button
                        type="button"
                        aria-label="查看设定改动留档"
                        class=format!("{TOOL_BUTTON} {FOCUS}")
                        title="查看世界观/角色/剧情历史设定改动留档与一键撤销"
                        on:click=move |_| app_ctx.is_setting_changes_modal_open.set(true)
                    >
                        <span aria-hidden="true">"📜"</span>
                        <span class="truncate">"留档"</span>
                    </button>
                    <button
                        type="button"
                        aria-label="打开作品管理"
                        class=format!("{TOOL_BUTTON} {FOCUS}")
                        title="新建 / 切换 / 删除作品"
                        on:click=move |_| app_ctx.is_novel_manager_open.set(true)
                    >
                        <span aria-hidden="true">"📚"</span>
                        <span class="truncate">"作品"</span>
                    </button>
                    <button
                        type="button"
                        aria-label="打开回收站"
                        class=format!("{TOOL_BUTTON} {FOCUS}")
                        title="打开卷章与设定废弃回收站"
                        on:click=move |_| app_ctx.is_trash_modal_open.set(true)
                    >
                        <span aria-hidden="true">"🗑️"</span>
                        <span class="truncate">"回收站"</span>
                    </button>
                    <button
                        type="button"
                        aria-label="导入文稿"
                        class=format!("{TOOL_BUTTON} {FOCUS}")
                        title="批量导入外部 txt/md 文稿并智能拆卷拆章"
                        on:click=move |_| app_ctx.is_import_modal_open.set(true)
                    >
                        <span aria-hidden="true">"📥"</span>
                        <span class="truncate">"导入"</span>
                    </button>
                    <button
                        type="button"
                        aria-label="导出作品"
                        class=format!("{TOOL_BUTTON} {FOCUS}")
                        title="把作品导出为 txt / docx / epub，用于投稿或发布"
                        on:click=move |_| {
                            // 每次打开都清掉上一次的进度与结果，
                            // 否则新一次导出会先闪出旧进度条。
                            app_ctx.export_progress.set(None);
                            app_ctx.export_summary.set(None);
                            app_ctx.export_error.set(None);
                            app_ctx.is_export_modal_open.set(true);
                        }
                    >
                        <span aria-hidden="true">"📤"</span>
                        <span class="truncate">"导出"</span>
                    </button>
                </div>

                // Row 2: Quick Theme Toggle & App Version
                <div class="flex min-w-0 items-center justify-between gap-2 px-0.5 text-[11px] text-[var(--text-muted)]">
                    <button
                        type="button"
                        class=format!("flex min-w-0 items-center gap-1 truncate rounded px-1 py-0.5 transition-colors hover:bg-[var(--surface-subtle)] hover:text-[var(--text-primary)] cursor-pointer {FOCUS}")
                        title="快速切换浅色 / 深色 / 跟随系统模式"
                        on:click=move |_| crate::theme::cycle_theme(app_ctx)
                    >
                        {move || crate::theme::theme_label(&app_ctx.theme.get())}
                    </button>
                    <button
                        type="button"
                        aria-label=move || if app_ctx.has_update_badge.get() { "查看版本更新与关于信息，有新版本" } else { "查看版本与关于信息" }
                        aria-current=move || app_ctx.has_update_badge.get().then_some("true")
                        class=format!("flex shrink-0 items-center gap-1 rounded font-mono text-[10px] tracking-tight transition-colors hover:bg-[var(--surface-subtle)] hover:text-[var(--accent-color)] cursor-pointer {FOCUS}")
                        title="点击查看版本更新与关于信息"
                        on:click=move |_| {
                            if app_ctx.available_update.get().is_some() {
                                app_ctx.is_update_modal_open.set(true);
                            } else {
                                app_ctx.is_config_open.set(true);
                            }
                        }
                    >
                        <span>{concat!("v", env!("CARGO_PKG_VERSION"))}</span>
                        {move || if app_ctx.has_update_badge.get() {
                            view! {
                                <span class="rounded bg-[var(--accent-color)] px-1 py-0.5 text-[8px] font-bold text-white animate-pulse">
                                    "↑ 新版"
                                </span>
                            }.into_any()
                        } else {
                            view! { <span></span> }.into_any()
                        }}
                    </button>
                </div>
            </div>
        </aside>
    }
}
