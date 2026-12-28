use crate::bridge::theme::{apply_glass_mode, apply_wallpaper};
use crate::components::icons::{
    IconBookOpen, IconChevronDown, IconDroplet, IconImage, IconMoon, IconPanelRight, IconPlus,
    IconSettings, IconSun, IconUpload,
};
use crate::state::AppContext;
use leptos::prelude::*;
use shared_types::Volume;

#[component]
pub fn FolioTopBar(app_ctx: AppContext) -> impl IntoView {
    let active_view = move || app_ctx.active_view.get();
    let chapter_title = move || {
        app_ctx
            .current_chapter
            .get()
            .map(|c| c.title)
            .unwrap_or_else(|| "选择或新建章节".to_string())
    };

    let on_toggle_glass = move |_| {
        let next = if app_ctx.glass_mode.get_untracked() == "clear" {
            "frosted"
        } else {
            "clear"
        };
        app_ctx.glass_mode.set(next.to_string());
        apply_glass_mode(next);
    };

    let on_toggle_wallpaper = move |_| {
        let next = if app_ctx.wallpaper.get_untracked() == "sunset" {
            "seascape"
        } else {
            "sunset"
        };
        app_ctx.wallpaper.set(next.to_string());
        apply_wallpaper(next);
    };

    let on_open_export = move |_| {
        app_ctx.export_progress.set(None);
        app_ctx.export_summary.set(None);
        app_ctx.export_error.set(None);
        app_ctx.is_export_modal_open.set(true);
    };

    let on_quick_create_chapter = move |_| {
        if let Some(vol) = app_ctx.current_volume.get() {
            crate::components::structure_panel::chapter_list::create_chapter_in_volume(
                app_ctx, vol.id,
            );
            app_ctx.active_view.set("write".to_string());
        } else if let Some(first_vol) = app_ctx.volumes_list.get().first() {
            crate::components::structure_panel::chapter_list::create_chapter_in_volume(
                app_ctx,
                first_vol.id.clone(),
            );
            app_ctx.active_view.set("write".to_string());
        } else if let Some(novel) = app_ctx.current_novel.get() {
            let novel_id = novel.id;
            leptos::task::spawn_local(async move {
                if let Ok(new_vol) = crate::tauri_api::invoke_cmd("create_volume")
                    .arg("novel_id", novel_id.clone())
                    .arg("title", "第一卷".to_string())
                    .arg("summary", "".to_string())
                    .send::<Volume>()
                    .await
                {
                    let vol_id = new_vol.id.clone();
                    app_ctx.volumes_list.update(|v| v.push(new_vol.clone()));
                    app_ctx.current_volume.set(Some(new_vol));
                    crate::components::structure_panel::chapter_list::create_chapter_in_volume(
                        app_ctx, vol_id,
                    );
                    app_ctx.active_view.set("write".to_string());
                }
            });
        }
    };

    view! {
        <header
            class="folio-topbar h-12 shrink-0 px-3.5 md:px-4 flex items-center justify-between gap-3 select-none z-30"
            data-tauri-drag-region=""
        >
            // Left cluster: Brand wordmark + segmented view switch (写作 | 设定 | 目录)
            <div class="flex items-center gap-3 min-w-0 shrink-0">
                <button
                    type="button"
                    class="flex items-center gap-2 text-[var(--text-primary)] hover:opacity-90 transition-opacity cursor-pointer"
                    title="Easy-writing · 小说工作台"
                    on:click=move |_| app_ctx.active_view.set("write".to_string())
                >
                    <IconBookOpen class="w-4 h-4 text-[var(--text-primary)]" />
                    <span class="hidden sm:inline text-[13px] font-semibold tracking-tight">"Folio"</span>
                </button>

                <nav class="folio-seg" role="tablist" aria-label="工作台视图">
                    <button
                        type="button"
                        role="tab"
                        class="folio-seg-item"
                        aria-selected=move || (active_view() == "write").to_string()
                        data-active=move || (active_view() == "write").to_string()
                        on:click=move |_| app_ctx.active_view.set("write".to_string())
                    >
                        "写作"
                    </button>
                    <button
                        type="button"
                        role="tab"
                        class="folio-seg-item"
                        aria-selected=move || (active_view() == "settings").to_string()
                        data-active=move || (active_view() == "settings").to_string()
                        on:click=move |_| app_ctx.active_view.set("settings".to_string())
                    >
                        "设定"
                    </button>
                    <button
                        type="button"
                        role="tab"
                        class="folio-seg-item"
                        aria-selected=move || (active_view() == "structure").to_string()
                        data-active=move || (active_view() == "structure").to_string()
                        on:click=move |_| app_ctx.active_view.set("structure".to_string())
                    >
                        "目录"
                    </button>
                </nav>
            </div>

            // Center cluster: Pill-shaped chapter/draft switcher dropdown (visible in Write view)
            <div class=move || {
                if active_view() == "write" {
                    "flex-1 min-w-0 flex items-center justify-center"
                } else {
                    "hidden"
                }
            }>
                <button
                    type="button"
                    class="folio-pill-btn max-w-[340px] w-full sm:w-auto min-w-0 justify-between"
                    aria-label="切换章节或唤起命令面板"
                    title="点击切换章节或搜索命令 (⌘K)"
                    on:click=move |_| app_ctx.is_command_palette_open.set(true)
                >
                    <span class="truncate text-[var(--text-primary)] font-medium">{chapter_title}</span>
                    <span class="flex items-center gap-1.5 shrink-0">
                        <kbd class="hidden md:inline-flex items-center px-1.5 py-0.5 rounded bg-[var(--surface-subtle)] border border-[var(--border-color)] text-[10px] font-mono text-[var(--text-muted)] leading-none">
                            "⌘K"
                        </kbd>
                        <IconChevronDown class="w-3.5 h-3.5 text-[var(--text-muted)]" />
                    </span>
                </button>
            </div>

            // Right cluster: Wallpaper cycle + Theme toggle + Glass mode droplet + Settings + Inspector toggle + Export
            <div class="flex items-center gap-1.5 md:gap-2 shrink-0">
                <div class="relative group">
                    <button
                        type="button"
                        class="folio-icon-btn"
                        aria-label="切换古典油画背景"
                        on:click=on_toggle_wallpaper
                    >
                        <IconImage class="w-3.5 h-3.5" />
                    </button>
                    <span class="folio-tooltip">
                        {move || if app_ctx.wallpaper.get() == "sunset" { "日落林景油画" } else { "古典海景油画" }}
                    </span>
                </div>

                <div class="relative group">
                    <button
                        type="button"
                        class="folio-icon-btn"
                        aria-label="切换明暗主题"
                        on:click=move |_| crate::theme::cycle_theme(app_ctx)
                    >
                        {move || {
                            if app_ctx.theme.get() == "dark" {
                                view! { <IconMoon class="w-3.5 h-3.5" /> }.into_any()
                            } else {
                                view! { <IconSun class="w-3.5 h-3.5" /> }.into_any()
                            }
                        }}
                    </button>
                    <span class="folio-tooltip">
                        {move || match app_ctx.theme.get().as_str() {
                            "dark" => "暖炭灰深色（点击切浅色）",
                            "light" => "雅致浅色（点击切宣纸）",
                            "sepia" => "护眼宣纸（点击切深色）",
                            _ => "跟随系统（点击切深色）",
                        }}
                    </span>
                </div>

                <div class="relative group">
                    <button
                        type="button"
                        class="folio-icon-btn"
                        aria-label="切换玻璃通透度"
                        aria-pressed=move || app_ctx.glass_mode.get() == "clear"
                        data-active=move || (app_ctx.glass_mode.get() == "clear").to_string()
                        on:click=on_toggle_glass
                    >
                        <IconDroplet class="w-3.5 h-3.5" />
                    </button>
                    <span class="folio-tooltip">
                        {move || if app_ctx.glass_mode.get() == "clear" { "Clear glass · 通透玻璃" } else { "Frosted glass · 磨砂玻璃" }}
                    </span>
                </div>

                <div class="relative group">
                    <button
                        type="button"
                        class="folio-icon-btn"
                        aria-label="打开系统设置"
                        on:click=move |_| app_ctx.is_config_open.set(true)
                    >
                        <IconSettings class="w-3.5 h-3.5" />
                    </button>
                    <span class="folio-tooltip">"系统设置"</span>
                </div>

                {move || {
                    if active_view() == "write" {
                        view! {
                            <div class="relative group">
                                <button
                                    type="button"
                                    class="folio-icon-btn"
                                    aria-label=move || if app_ctx.right_panel_open.get() { "收起右侧检查器" } else { "展开右侧检查器" }
                                    aria-expanded=move || app_ctx.right_panel_open.get()
                                    data-active=move || app_ctx.right_panel_open.get().to_string()
                                    on:click=move |_| app_ctx.right_panel_open.update(|v| *v = !*v)
                                >
                                    <IconPanelRight class="w-3.5 h-3.5" />
                                </button>
                                <span class="folio-tooltip">
                                    {move || if app_ctx.right_panel_open.get() { "收起检查器" } else { "展开检查器" }}
                                </span>
                            </div>
                        }.into_any()
                    } else {
                        view! { <span></span> }.into_any()
                    }
                }}

                {move || {
                    if active_view() == "structure" {
                        view! {
                            <button
                                type="button"
                                class="folio-pill-btn text-[var(--text-primary)] font-medium"
                                on:click=on_quick_create_chapter
                            >
                                <IconPlus class="w-3.5 h-3.5" />
                                <span class="hidden sm:inline">"新建章节"</span>
                            </button>
                        }.into_any()
                    } else {
                        view! {
                            <button
                                type="button"
                                class="folio-pill-btn text-[var(--text-primary)] font-medium"
                                aria-label="导出作品"
                                on:click=on_open_export
                            >
                                <IconUpload class="w-3.5 h-3.5" />
                                <span class="hidden sm:inline">"导出"</span>
                            </button>
                        }.into_any()
                    }
                }}
            </div>
        </header>
    }
}
