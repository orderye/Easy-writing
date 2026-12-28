use crate::components::icons::{IconAlertTriangle, IconCheck, IconRefresh, IconZap};
use crate::save_state::SaveStatus;
use crate::state::AppContext;
use leptos::prelude::*;

#[component]
pub fn StatusBar(app_ctx: AppContext) -> impl IntoView {
    let word_count = move || app_ctx.word_count.get();

    // 阅读时间预估（按中文平均 400 字/分钟）
    let reading_time = move || {
        let count = word_count();
        if count == 0 {
            0
        } else {
            (count as f64 / 400.0).ceil() as u32
        }
    };

    let status_view = move || {
        match app_ctx.save_status.get() {
        SaveStatus::Dirty => view! {
            <span class="flex items-center gap-1.5 text-[var(--warning-color)] font-medium whitespace-nowrap">
                <span class="w-1.5 h-1.5 rounded-full bg-[var(--warning-color)] animate-pulse"></span>
                <span>"有未保存修改"</span>
            </span>
        }.into_any(),
        SaveStatus::Saving => view! {
            <span class="flex items-center gap-1.5 text-[var(--info-color)] font-medium whitespace-nowrap">
                <IconRefresh class="w-3 h-3 animate-spin" />
                <span>"正在保存..."</span>
            </span>
        }.into_any(),
        SaveStatus::Error => view! {
            <span class="flex items-center gap-1.5 text-[var(--danger-color)] font-medium whitespace-nowrap">
                <IconAlertTriangle class="w-3 h-3" />
                <span>"保存失败"</span>
            </span>
        }.into_any(),
        SaveStatus::Saved => view! {
            <span class="flex items-center gap-1.5 text-[var(--success-color)] font-medium whitespace-nowrap">
                <IconCheck class="w-3 h-3" />
                <span>"已保存"</span>
            </span>
        }.into_any(),
    }
    };

    view! {
        <div
            class="h-[30px] border-t border-[var(--border-color)]/60 bg-transparent px-4 sm:px-8 md:px-12 flex items-center gap-2 md:gap-4 text-[11px] text-[var(--text-muted)] select-none z-10 shrink-0 overflow-hidden"
            role="status"
            aria-label="写作状态"
        >
            <div class="flex items-center gap-2 md:gap-3 min-w-0 flex-1 overflow-hidden">
                <span class="flex items-center gap-1 whitespace-nowrap shrink-0">
                    <span class="hidden sm:inline">"本章字数: "</span>
                    <strong class="font-semibold text-[var(--text-primary)]">{word_count}</strong>
                    <span>" 字"</span>
                    <span class="hidden lg:inline text-[var(--text-muted)]">
                        {move || format!("(约 {} 分钟读完)", reading_time())}
                    </span>
                </span>

                <span class="flex items-center gap-1.5 shrink-0" aria-live="polite">
                    {status_view}
                </span>

                // 自动保存连续失败时的常驻告警
                {move || {
                    app_ctx
                        .save_alert
                        .get()
                        .map(|msg| {
                            let title = msg.clone();
                            view! {
                                <span
                                    class="flex items-center gap-1 min-w-0 max-w-48 md:max-w-80 truncate font-semibold text-[var(--danger-color)] bg-[var(--surface-subtle)] px-1.5 py-0.5 rounded"
                                    title=title
                                >
                                    <IconAlertTriangle class="w-3 h-3 shrink-0" />
                                    <span class="truncate">{msg}</span>
                                </span>
                            }
                        })
                }}
            </div>

            <div class="flex items-center gap-1.5 md:gap-3 shrink-0">
                // 每日目标进度
                {move || {
                    let net = app_ctx.today_net_words.get();
                    let goal = app_ctx.daily_goal.get();
                    if goal > 0 {
                        let pct = ((net as f64 / goal as f64) * 100.0).round() as i64;
                        let pct = pct.clamp(0, 999);
                        view! {
                            <span class="hidden md:inline font-medium text-[var(--text-secondary)] whitespace-nowrap">
                                <span class="text-[var(--text-muted)]">"今日 "</span>
                                {format!("{net}/{goal} 字 ({pct}%)")}
                            </span>
                        }.into_any()
                    } else {
                        view! {
                            <span class="hidden md:inline font-medium text-[var(--text-secondary)] whitespace-nowrap">
                                {format!("今日 {net} 字")}
                            </span>
                        }.into_any()
                    }
                }}

                // 伏笔未回收与超期只读计数（T10）：点击直达左栏伏笔看板
                {move || {
                    let rows = app_ctx.foreshadow_board.get();
                    let unresolved = rows.iter().filter(|r| r.status == "planted").count();
                    if unresolved == 0 {
                        return None;
                    }
                    let overdue = rows.iter().filter(|r| r.overdue).count();
                    let label = if overdue > 0 {
                        format!("伏笔 {unresolved} (超期 {overdue})")
                    } else {
                        format!("伏笔 {unresolved}")
                    };
                    let cls = if overdue > 0 {
                        "hidden sm:inline hover:text-[var(--warning-color)] cursor-pointer font-medium text-[var(--warning-color)] transition-colors whitespace-nowrap"
                    } else {
                        "hidden sm:inline hover:text-[var(--text-primary)] cursor-pointer font-medium text-[var(--text-secondary)] transition-colors whitespace-nowrap"
                    };
                    Some(view! {
                        <button
                            type="button"
                            class=cls
                            aria-label="查看伏笔看板"
                            title="点击查看伏笔看板"
                            on:click=move |_| {
                                app_ctx.active_settings_tab.set("foreshadow".to_string());
                                app_ctx.left_panel_open.set(true);
                                app_ctx.active_view.set("settings".to_string());
                            }
                        >
                            {label}
                        </button>
                    })
                }}

                <button
                    type="button"
                    class=move || {
                        if app_ctx.is_ghost_completion_enabled.get() {
                            "lg-badge px-2 py-0.5 hover:text-[var(--accent-color)] cursor-pointer flex items-center gap-1 transition-colors text-[var(--accent-color)] font-medium whitespace-nowrap"
                        } else {
                            "px-1.5 py-0.5 rounded-full hover:bg-[var(--surface-subtle)] hover:text-[var(--text-secondary)] cursor-pointer flex items-center gap-1 transition-colors text-[var(--text-muted)] whitespace-nowrap"
                        }
                    }
                    aria-pressed=move || app_ctx.is_ghost_completion_enabled.get()
                    aria-label="切换词库补全"
                    title="点击切换：小说词库实时灰字预测补全 (按 Tab 键一键确认)"
                    on:click=move |_| {
                        app_ctx.is_ghost_completion_enabled.update(|v| *v = !*v);
                    }
                >
                    <IconZap class="w-3.5 h-3.5" />
                    <span class="hidden lg:inline">
                        {move || {
                            if app_ctx.is_ghost_completion_enabled.get() {
                                "词库补全: 开 (Tab确认)"
                            } else {
                                "词库补全: 关"
                            }
                        }}
                    </span>
                </button>

                <span class="hidden xl:inline text-[var(--text-muted)] whitespace-nowrap">"⌘S 保存 · ⌘K 跳转"</span>
            </div>
        </div>
    }
}
