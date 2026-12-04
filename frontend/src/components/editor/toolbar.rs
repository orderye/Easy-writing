use crate::bridge::tiptap;
use crate::components::editor::image_upload::{pick_and_save_image, UploadEvent};
use crate::components::icons::{IconFolder, IconImage};
use crate::state::AppContext;
use leptos::prelude::*;

fn toolbar_button_class(active: bool) -> &'static str {
    if active {
        "h-8 min-w-8 px-2 flex items-center justify-center text-xs font-semibold rounded-md bg-[var(--accent-soft)] text-[var(--accent-color)] transition-colors cursor-pointer whitespace-nowrap"
    } else {
        "h-8 min-w-8 px-2 flex items-center justify-center text-xs font-medium rounded-md text-[var(--text-secondary)] hover:bg-[var(--surface-subtle)] hover:text-[var(--text-primary)] transition-colors cursor-pointer whitespace-nowrap"
    }
}

#[component]
pub fn EditorToolbar(app_ctx: AppContext) -> impl IntoView {
    let is_uploading = RwSignal::new(false);
    let upload_msg = RwSignal::new(String::new());
    let heading = RwSignal::new(0_u8);
    let bold = RwSignal::new(false);
    let italic = RwSignal::new(false);
    let underline = RwSignal::new(false);
    let alignment = RwSignal::new("left");
    let bullet_list = RwSignal::new(false);
    let ordered_list = RwSignal::new(false);
    let blockquote = RwSignal::new(false);

    Effect::new(move |_| {
        let _ = app_ctx.current_chapter.get();
        heading.set(0);
        bold.set(false);
        italic.set(false);
        underline.set(false);
        alignment.set("left");
        bullet_list.set(false);
        ordered_list.set(false);
        blockquote.set(false);
    });

    // 插图：选择文件 → 读 base64 → 落库为 asset → 插入 asset:// URL
    let on_insert_image = move |_| {
        if is_uploading.get() {
            return;
        }
        pick_and_save_image(
            app_ctx,
            move |ev| match ev {
                UploadEvent::Started => {
                    is_uploading.set(true);
                    upload_msg.set("正在保存图片...".to_string());
                }
                UploadEvent::Failed(msg) => {
                    upload_msg.set(msg);
                    is_uploading.set(false);
                }
            },
            move |rel_path, name| {
                let canonical_src = format!("asset://local/{}", rel_path);
                tiptap::insert_image(&canonical_src, &name);
                app_ctx.mark_editor_dirty();
                upload_msg.set("✓ 图片已插入".to_string());
                is_uploading.set(false);
            },
        );
    };

    let on_open_gallery = move |_| app_ctx.is_asset_gallery_open.set(true);

    let has_chapter = move || app_ctx.current_chapter.get().is_some();

    view! {
        <div
            class=move || {
                let base_classes = "h-10 border-b border-[var(--border-color)] surface-panel px-2 md:px-3 flex items-center gap-1 md:gap-2 select-none z-10 shrink-0 overflow-x-auto overscroll-x-contain [scrollbar-width:thin]";
                if has_chapter() {
                    base_classes.to_string()
                } else {
                    format!("{base_classes} opacity-40 pointer-events-none")
                }
            }
            role="toolbar"
            aria-label="正文格式工具栏"
        >
            <div class="flex items-center gap-0.5 shrink-0" role="group" aria-label="标题级别">
                <button
                    type="button"
                    class=move || toolbar_button_class(heading.get() == 1)
                    aria-pressed=move || heading.get() == 1
                    aria-label="一级标题"
                    title="一级标题"
                    on:click=move |_| {
                        tiptap::toggle_heading(1);
                        heading.update(|value| *value = if *value == 1 { 0 } else { 1 });
                    }
                >
                    "H1"
                </button>
                <button
                    type="button"
                    class=move || toolbar_button_class(heading.get() == 2)
                    aria-pressed=move || heading.get() == 2
                    aria-label="二级标题"
                    title="二级标题"
                    on:click=move |_| {
                        tiptap::toggle_heading(2);
                        heading.update(|value| *value = if *value == 2 { 0 } else { 2 });
                    }
                >
                    "H2"
                </button>
                <button
                    type="button"
                    class=move || toolbar_button_class(heading.get() == 3)
                    aria-pressed=move || heading.get() == 3
                    aria-label="三级标题"
                    title="三级标题"
                    on:click=move |_| {
                        tiptap::toggle_heading(3);
                        heading.update(|value| *value = if *value == 3 { 0 } else { 3 });
                    }
                >
                    "H3"
                </button>
            </div>

            <div class="flex items-center gap-0.5 shrink-0" role="group" aria-label="文字样式">
                <button
                    type="button"
                    class=move || toolbar_button_class(bold.get())
                    aria-pressed=move || bold.get()
                    aria-label="加粗"
                    title="加粗 (⌘B)"
                    on:click=move |_| {
                        tiptap::toggle_bold();
                        bold.update(|value| *value = !*value);
                    }
                >
                    "B"
                </button>
                <button
                    type="button"
                    class=move || toolbar_button_class(italic.get())
                    aria-pressed=move || italic.get()
                    aria-label="斜体"
                    title="斜体 (⌘I)"
                    on:click=move |_| {
                        tiptap::toggle_italic();
                        italic.update(|value| *value = !*value);
                    }
                >
                    "I"
                </button>
                <button
                    type="button"
                    class=move || toolbar_button_class(underline.get())
                    aria-pressed=move || underline.get()
                    aria-label="下划线"
                    title="下划线 (⌘U)"
                    on:click=move |_| {
                        tiptap::toggle_underline();
                        underline.update(|value| *value = !*value);
                    }
                >
                    "U"
                </button>
            </div>

            <div class="flex items-center gap-0.5 shrink-0" role="group" aria-label="段落对齐">
                <button
                    type="button"
                    class=move || toolbar_button_class(alignment.get() == "left")
                    aria-pressed=move || alignment.get() == "left"
                    aria-label="左对齐"
                    title="左对齐"
                    on:click=move |_| {
                        tiptap::set_text_align("left");
                        alignment.set("left");
                    }
                >
                    "左"
                </button>
                <button
                    type="button"
                    class=move || toolbar_button_class(alignment.get() == "center")
                    aria-pressed=move || alignment.get() == "center"
                    aria-label="居中对齐"
                    title="居中对齐"
                    on:click=move |_| {
                        tiptap::set_text_align("center");
                        alignment.set("center");
                    }
                >
                    "中"
                </button>
                <button
                    type="button"
                    class=move || toolbar_button_class(alignment.get() == "right")
                    aria-pressed=move || alignment.get() == "right"
                    aria-label="右对齐"
                    title="右对齐"
                    on:click=move |_| {
                        tiptap::set_text_align("right");
                        alignment.set("right");
                    }
                >
                    "右"
                </button>
            </div>

            <div class="flex items-center gap-0.5 shrink-0" role="group" aria-label="列表与引用">
                <button
                    type="button"
                    class=move || toolbar_button_class(bullet_list.get())
                    aria-pressed=move || bullet_list.get()
                    aria-label="无序列表"
                    title="无序列表"
                    on:click=move |_| {
                        tiptap::toggle_bullet_list();
                        bullet_list.update(|value| *value = !*value);
                    }
                >
                    "• 列表"
                </button>
                <button
                    type="button"
                    class=move || toolbar_button_class(ordered_list.get())
                    aria-pressed=move || ordered_list.get()
                    aria-label="有序列表"
                    title="有序列表"
                    on:click=move |_| {
                        tiptap::toggle_ordered_list();
                        ordered_list.update(|value| *value = !*value);
                    }
                >
                    "1. 列表"
                </button>
                <button
                    type="button"
                    class=move || toolbar_button_class(blockquote.get())
                    aria-pressed=move || blockquote.get()
                    aria-label="引用块"
                    title="引用块"
                    on:click=move |_| {
                        tiptap::toggle_blockquote();
                        blockquote.update(|value| *value = !*value);
                    }
                >
                    "“ 引用"
                </button>
                <button
                    type="button"
                    class=toolbar_button_class(false)
                    aria-label="插入分割线"
                    title="分割线"
                    on:click=move |_| tiptap::insert_horizontal_rule()
                >
                    "— 分隔"
                </button>
            </div>

            <div class="flex items-center gap-0.5 shrink-0" role="group" aria-label="图片与资产">
                <button
                    type="button"
                    class=toolbar_button_class(false)
                    aria-label="插入图片"
                    title="插入图片（保存到本地资产库，随 WebDAV 增量备份）"
                    disabled=move || is_uploading.get()
                    on:click=on_insert_image
                >
                    <IconImage class="w-3.5 h-3.5" />
                    <span>{move || if is_uploading.get() { "处理中" } else { "图片" }}</span>
                </button>

                <button
                    type="button"
                    class=toolbar_button_class(false)
                    aria-label="打开图库"
                    title="打开图库（已入库图片：插入、体检、统计）"
                    on:click=on_open_gallery
                >
                    <IconFolder class="w-3.5 h-3.5" />
                    <span>"图库"</span>
                </button>
            </div>

            {move || {
                let msg = upload_msg.get();
                if msg.is_empty() {
                    view! { <span></span> }.into_any()
                } else if msg.starts_with('✓') {
                    view! {
                        <span class="shrink-0 text-[11px] text-[var(--success-color)] bg-[var(--surface-subtle)] font-medium px-1.5 py-0.5 rounded" role="status">
                            {msg}
                        </span>
                    }.into_any()
                } else {
                    view! {
                        <span class="shrink-0 text-[11px] text-[var(--danger-color)] bg-[var(--surface-subtle)] font-medium px-1.5 py-0.5 rounded" role="status">
                            {msg}
                        </span>
                    }.into_any()
                }
            }}

            <div class="flex-1 min-w-2 shrink-0"></div>

            <div class="flex items-center gap-0.5 shrink-0" role="group" aria-label="编辑历史">
                <button
                    type="button"
                    class=toolbar_button_class(false)
                    aria-label="撤销"
                    title="撤销 (⌘Z)"
                    on:click=move |_| tiptap::undo()
                >
                    "撤销"
                </button>
                <button
                    type="button"
                    class=toolbar_button_class(false)
                    aria-label="重做"
                    title="重做 (⌘⇧Z)"
                    on:click=move |_| tiptap::redo()
                >
                    "重做"
                </button>
            </div>
        </div>
    }
}
