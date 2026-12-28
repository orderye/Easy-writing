use crate::components::common::modal::ModalShell;
use crate::components::icons::{
    IconBookOpen, IconCheck, IconDownload, IconFileText, IconHistory, IconImage, IconMaximize,
    IconPlus, IconSave, IconSearch, IconSettings, IconSparkles, IconZap,
};
use crate::components::structure_panel::chapter_list::request_switch_chapter;
use crate::components::structure_panel::save_button::perform_save;
use crate::state::AppContext;
use leptos::prelude::*;
use shared_types::ChapterHeader;

#[derive(Clone, Copy)]
pub struct CommandItem {
    pub id: &'static str,
    pub title: &'static str,
    pub category: &'static str,
    pub shortcut: Option<&'static str>,
}

pub const ALL_COMMANDS: &[CommandItem] = &[
    CommandItem {
        id: "save",
        title: "立即保存当前章节",
        category: "创作",
        shortcut: Some("⌘S"),
    },
    CommandItem {
        id: "search",
        title: "全文搜索与批量替换",
        category: "导航",
        shortcut: Some("⌘F"),
    },
    CommandItem {
        id: "focus_mode",
        title: "切换专注模式（隐藏左右两栏）",
        category: "视图",
        shortcut: Some("⌘⇧F"),
    },
    CommandItem {
        id: "typewriter_mode",
        title: "切换打字机模式（光标行垂直居中）",
        category: "视图",
        shortcut: Some("⌘⇧T"),
    },
    CommandItem {
        id: "spotlight_mode",
        title: "切换段落聚光灯模式（淡化非编辑段落）",
        category: "视图",
        shortcut: None,
    },
    CommandItem {
        id: "export",
        title: "导出作品（TXT / Word DOCX / EPUB）",
        category: "发布",
        shortcut: None,
    },
    CommandItem {
        id: "gallery",
        title: "打开本地资产图库",
        category: "资产",
        shortcut: None,
    },
    CommandItem {
        id: "foreshadow",
        title: "打开伏笔看板与回收追踪",
        category: "设定",
        shortcut: None,
    },
    CommandItem {
        id: "revisions",
        title: "查看章节版本历史与时间轴",
        category: "安全",
        shortcut: None,
    },
    CommandItem {
        id: "extract",
        title: "AI 提炼设定（世界观/人物/剧情线）",
        category: "AI 助手",
        shortcut: None,
    },
    CommandItem {
        id: "config",
        title: "系统设置（大模型 / WebDAV 备份 / 偏好）",
        category: "系统",
        shortcut: None,
    },
    CommandItem {
        id: "theme_light",
        title: "切换为「皓月雅白」主题",
        category: "主题",
        shortcut: None,
    },
    CommandItem {
        id: "theme_sepia",
        title: "切换为「水墨宣纸」护眼主题",
        category: "主题",
        shortcut: None,
    },
    CommandItem {
        id: "theme_dark",
        title: "切换为「墨石深灰」暗黑主题",
        category: "主题",
        shortcut: None,
    },
];

#[component]
pub fn CommandPalette(app_ctx: AppContext) -> impl IntoView {
    let is_open = move || app_ctx.is_command_palette_open.get();
    let query = RwSignal::new(String::new());
    let selected_index = RwSignal::new(0usize);

    let filtered_chapters = move || -> Vec<ChapterHeader> {
        let q = query.get().trim().to_lowercase();
        let all = app_ctx.chapters_map.get();
        if q.is_empty() {
            all
        } else {
            all.into_iter()
                .filter(|c| c.title.to_lowercase().contains(&q))
                .collect()
        }
    };

    let filtered_commands = move || -> Vec<CommandItem> {
        let q = query.get().trim().to_lowercase();
        if q.is_empty() {
            ALL_COMMANDS.to_vec()
        } else {
            ALL_COMMANDS
                .iter()
                .filter(|item| {
                    item.title.to_lowercase().contains(&q)
                        || item.category.to_lowercase().contains(&q)
                })
                .copied()
                .collect()
        }
    };

    Effect::new(move |_| {
        if app_ctx.is_command_palette_open.get() {
            selected_index.set(0);
        }
    });

    let persist_theme = move |theme_val: &'static str| {
        crate::theme::set_theme(app_ctx, theme_val);
    };

    let on_execute = move |id: &'static str| {
        app_ctx.is_command_palette_open.set(false);
        match id {
            "save" => perform_save(app_ctx),
            "search" => app_ctx.is_search_open.set(true),
            "focus_mode" => app_ctx.is_focus_mode.update(|v| *v = !*v),
            "typewriter_mode" => app_ctx.is_typewriter_mode.update(|v| *v = !*v),
            "spotlight_mode" => app_ctx.is_spotlight_mode.update(|v| *v = !*v),
            "export" => app_ctx.is_export_modal_open.set(true),
            "gallery" => app_ctx.is_asset_gallery_open.set(true),
            "foreshadow" => {
                app_ctx.active_settings_tab.set("foreshadow".to_string());
                app_ctx.left_panel_open.set(true);
                app_ctx.active_view.set("settings".to_string());
            }
            "revisions" => {
                if app_ctx.current_chapter.get().is_some() {
                    app_ctx.is_revisions_modal_open.set(true);
                }
            }
            "extract" => app_ctx.is_extract_modal_open.set(true),
            "config" => app_ctx.is_config_open.set(true),
            "theme_light" => persist_theme("light"),
            "theme_sepia" => persist_theme("sepia"),
            "theme_dark" => persist_theme("dark"),
            _ => {}
        }
    };

    view! {
        {move || {
            if is_open() {
                Some(view! {
                    <ModalShell on_close=Callback::new(move |_| app_ctx.is_command_palette_open.set(false)) overlay="z-50 items-start justify-center pt-[8vh] bg-black/30 backdrop-blur-md select-none" aria_label="命令面板".to_string()>
                        <div
                            class="w-full max-w-xl max-h-[calc(100dvh-4rem)] surface-modal lg-modal overflow-hidden flex flex-col animate-in fade-in zoom-in-95"
                            on:click=move |e| e.stop_propagation()
                        >
                            // 输入框（不随 query 变化销毁重建，保障中文输入法与焦点稳定）
                            <div class="flex shrink-0 items-center px-4 py-3.5 border-b border-[var(--border-color)] gap-3">
                                <IconSearch class="w-5 h-5 text-[var(--text-muted)]" />
                                <input
                                    type="text"
                                    class="folio-cmd-input flex-1 bg-transparent text-sm text-[var(--text-primary)] placeholder:text-[var(--text-muted)] focus:outline-none"
                                    aria-label="搜索命令"
                                    aria-controls="command-results"
                                    aria-activedescendant=move || {
                                        let list = filtered_commands();
                                        if list.is_empty() { String::new() } else { format!("command-option-{}", selected_index.get().min(list.len() - 1)) }
                                    }
                                    placeholder="跳转章节、搜索指令或新建草稿..."
                                    autofocus=true
                                    prop:value=move || query.get()
                                    on:input=move |e| {
                                        query.set(event_target_value(&e));
                                        selected_index.set(0);
                                    }
                                    on:keydown=move |e: web_sys::KeyboardEvent| {
                                        let list = filtered_commands();
                                        if list.is_empty() {
                                            return;
                                        }
                                        match e.key().as_str() {
                                            "ArrowDown" => {
                                                e.prevent_default();
                                                selected_index.update(|idx| *idx = (*idx + 1) % list.len());
                                            }
                                            "ArrowUp" => {
                                                e.prevent_default();
                                                selected_index.update(|idx| {
                                                    *idx = if *idx == 0 { list.len() - 1 } else { *idx - 1 };
                                                });
                                            }
                                            "Enter" => {
                                                e.prevent_default();
                                                let idx = selected_index.get_untracked().min(list.len() - 1);
                                                on_execute(list[idx].id);
                                            }
                                            _ => {}
                                        }
                                    }
                                />
                                <kbd class="lg-badge px-2 py-0.5 text-[10px] font-mono text-[var(--text-muted)]">
                                    "ESC"
                                </kbd>
                            </div>

                            // 章节列表 + 命令列表（Folio ⌘K Draft Switcher 样式）
                            <div id="command-results"
                                role="listbox"
                                aria-label="可用章节与命令"
                                class="min-h-0 max-h-[min(28rem,calc(100dvh-14rem))] overflow-y-auto p-2 space-y-2">
                                {move || {
                                    let chs = filtered_chapters();
                                    let current_id = app_ctx.current_chapter.get().map(|c| c.id);
                                    if chs.is_empty() {
                                        view! { <div></div> }.into_any()
                                    } else {
                                        view! {
                                            <div class="space-y-0.5">
                                                <div class="px-2.5 pt-1 pb-1 folio-section-label">"章节切换"</div>
                                                {chs.into_iter().map(|ch| {
                                                    let ch_clone = ch.clone();
                                                    let is_current = current_id.as_deref() == Some(ch.id.as_str());
                                                    let status_label = match ch.status.as_str() {
                                                        "finalized" => "定稿",
                                                        "editing" => "修改中",
                                                        _ => "草稿",
                                                    };
                                                    let subtitle = format!("{} · {} 字", status_label, ch.word_count);
                                                    view! {
                                                        <button
                                                            type="button"
                                                            class=if is_current {
                                                                "w-full px-3 py-2 text-left rounded-xl bg-[var(--folio-card-hover)] border border-[var(--border-color)] flex items-center justify-between gap-3 cursor-pointer"
                                                            } else {
                                                                "w-full px-3 py-2 text-left rounded-xl hover:bg-[var(--folio-card-bg)] border border-transparent flex items-center justify-between gap-3 cursor-pointer transition-colors"
                                                            }
                                                            on:click=move |_| {
                                                                app_ctx.is_command_palette_open.set(false);
                                                                app_ctx.active_view.set("write".to_string());
                                                                request_switch_chapter(app_ctx, ch_clone.clone());
                                                            }
                                                        >
                                                            <div class="flex items-center gap-3 min-w-0">
                                                                <div class="w-7 h-7 rounded-lg flex items-center justify-center shrink-0 bg-[var(--folio-card-bg)] border border-[var(--border-color)] text-[var(--text-secondary)]">
                                                                    <IconFileText class="w-3.5 h-3.5" />
                                                                </div>
                                                                <div class="min-w-0">
                                                                    <div class="text-xs font-medium text-[var(--text-primary)] truncate">{ch.title.clone()}</div>
                                                                    <div class="text-[10px] text-[var(--text-muted)]">{subtitle}</div>
                                                                </div>
                                                            </div>
                                                            {if is_current {
                                                                view! { <IconCheck class="w-3.5 h-3.5 text-[var(--folio-amber-fg)] shrink-0" /> }.into_any()
                                                            } else {
                                                                view! { <span></span> }.into_any()
                                                            }}
                                                        </button>
                                                    }
                                                }).collect::<Vec<_>>()}
                                            </div>
                                        }.into_any()
                                    }
                                }}

                                <div class="space-y-0.5 pt-1 border-t border-[var(--border-color)]">
                                    <div class="px-2.5 pt-1.5 pb-1 folio-section-label">"快捷指令"</div>
                                {move || {
                                    let list = filtered_commands();
                                    let active_idx = selected_index.get();
                                    if list.is_empty() {
                                        view! {
                                            <div role="status" aria-live="polite" class="py-8 text-center text-xs text-[var(--text-muted)]">
                                                "未找到匹配的命令"
                                            </div>
                                        }.into_any()
                                    } else {
                                        list.into_iter().enumerate().map(|(idx, cmd)| {
                                            let cmd_id = cmd.id;
                                            let is_selected = idx == active_idx;
                                            let icon = match cmd.id {
                                                "save" => view! { <IconSave class="w-4 h-4 text-[var(--success-color)]" /> }.into_any(),
                                                "search" => view! { <IconSearch class="w-4 h-4 text-[var(--accent-color)]" /> }.into_any(),
                                                "focus_mode" | "typewriter_mode" | "spotlight_mode" => view! { <IconMaximize class="w-4 h-4 text-[var(--accent-color)]" /> }.into_any(),
                                                "export" => view! { <IconDownload class="w-4 h-4 text-[var(--warning-color)]" /> }.into_any(),
                                                "gallery" => view! { <IconImage class="w-4 h-4 text-[var(--accent-color)]" /> }.into_any(),
                                                "foreshadow" => view! { <IconBookOpen class="w-4 h-4 text-[var(--danger-color)]" /> }.into_any(),
                                                "revisions" => view! { <IconHistory class="w-4 h-4 text-[var(--folio-amber-fg)]" /> }.into_any(),
                                                "extract" => view! { <IconSparkles class="w-4 h-4 text-[var(--accent-color)]" /> }.into_any(),
                                                "config" => view! { <IconSettings class="w-4 h-4 text-[var(--text-muted)]" /> }.into_any(),
                                                _ => view! { <IconZap class="w-4 h-4 text-[var(--warning-color)]" /> }.into_any(),
                                            };

                                            view! {
                                                <button
                                                    class=if is_selected {
                                                        "w-full px-3 py-2 text-left rounded-xl bg-[var(--folio-card-hover)] border border-[var(--border-strong)] transition-all flex items-center justify-between group cursor-pointer"
                                                    } else {
                                                        "w-full px-3 py-2 text-left rounded-xl hover:bg-[var(--folio-card-bg)] border border-transparent transition-all flex items-center justify-between group cursor-pointer"
                                                    }
                                                    id=format!("command-option-{}", idx)
                                                    role="option"
                                                    aria-selected=is_selected
                                                    on:mouseenter=move |_| selected_index.set(idx)
                                                    on:click=move |_| on_execute(cmd_id)
                                                >
                                                    <div class="flex items-center gap-3">
                                                        <div class="p-1 rounded surface-subtle border border-[var(--border-color)]">
                                                            {icon}
                                                        </div>
                                                        <div class="flex flex-col">
                                                            <span class="text-xs font-medium text-[var(--text-primary)] group-hover:text-[var(--accent-color)] hover:text-[var(--accent-color)]">
                                                                {cmd.title}
                                                            </span>
                                                            <span class="text-[10px] text-[var(--text-muted)]">
                                                                {cmd.category}
                                                            </span>
                                                        </div>
                                                    </div>
                                                    {cmd.shortcut.map(|sc| view! {
                                                        <kbd class="lg-badge px-2 py-0.5 text-[10px] font-mono text-[var(--text-muted)] group-hover:text-[var(--text-secondary)]">
                                                            {sc}
                                                        </kbd>
                                                    })}
                                                </button>
                                            }
                                        }).collect::<Vec<_>>().into_any()
                                    }
                                }}
                                </div>
                            </div>

                            // 底部操作条（新建章节）
                            <div class="shrink-0 px-3 py-2 surface-subtle border-t border-[var(--border-color)] flex items-center justify-between text-[11px] text-[var(--text-muted)]">
                                <button
                                    type="button"
                                    class="flex items-center gap-1.5 font-medium text-[var(--text-secondary)] hover:text-[var(--text-primary)] cursor-pointer"
                                    on:click=move |_| {
                                        app_ctx.is_command_palette_open.set(false);
                                        if let Some(vol) = app_ctx.current_volume.get() {
                                            crate::components::structure_panel::chapter_list::create_chapter_in_volume(app_ctx, vol.id);
                                            app_ctx.active_view.set("write".to_string());
                                        }
                                    }
                                >
                                    <IconPlus class="w-3.5 h-3.5" />
                                    <span>"新建空白章节"</span>
                                </button>
                                <span>"↑↓ 移动 · ↵ 确认 · ⌘K 唤起"</span>
                            </div>
                        </div>
                    </ModalShell>
                })
            } else {
                None
            }
        }}
    }
}
