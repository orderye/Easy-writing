use crate::bridge::tiptap;
use crate::components::icons::IconSave;
use crate::save_state::{self, SaveStatus};
use crate::state::AppContext;
use crate::tauri_api::invoke_cmd;
use leptos::prelude::*;

/// 同步触发一次保存。按钮、⌘S、"保存并切换"都走这里。
pub fn perform_save(app_ctx: AppContext) {
    // 丢弃返回值：调用方（按钮 / ⌘S / 确认弹窗）不关心成败，
    // 状态已经由 perform_save_async 写进 save_status / save_alert。
    leptos::task::spawn_local(async move {
        let _ = perform_save_async(app_ctx).await;
    });
}

/// 执行一次保存并**等待其真正结束**，返回是否成功。
///
/// 之所以要有 async 版本：后台自动保存必须等到保存结束才知道成败，
/// 不能用 `sleep` 猜（请求慢于猜测阈值就会被误判为失败并触发退避）。
///
/// 状态判定交给 `save_state::resolve_save_status`：若保存期间用户又输入了内容
/// （`edit_seq` 已变），保存成功也不能标记为 "saved" —— 否则切章逻辑看到
/// "saved" 就直接切走，那段输入会被静默丢弃。
pub async fn perform_save_async(app_ctx: AppContext) -> save_state::SaveOutcome {
    if app_ctx.save_status.get_untracked() == SaveStatus::Saving {
        return save_state::SaveOutcome::EditedDuringSave;
    }

    let Some(mut chapter) = app_ctx.current_chapter.get_untracked() else {
        // 没有当前章节，视为无事发生（不算失败，避免自动保存误报）
        return save_state::SaveOutcome::Saved;
    };

    // 编辑器尚未挂载时，桥接的 get_content_* 会返回 "{}"/""/0。
    // 此时保存会把整章正文覆盖成空文档 —— 这是不可恢复的数据丢失。
    if !app_ctx.is_editor_mounted.get_untracked() {
        app_ctx.save_alert.set(Some(
            "编辑器尚未就绪，已阻止保存以免覆盖正文。请等编辑器加载完成后再试。".to_string(),
        ));
        return save_state::SaveOutcome::Failed;
    }
    // 切章/装载的 set_content 失败时，编辑器里仍是上一章内容；
    // 此时保存会把上一章正文写进当前 chapter.id。pending 未回放就不许保存。
    if app_ctx.pending_editor_content.get_untracked().is_some() {
        app_ctx.save_alert.set(Some(
            "编辑器尚未装好当前章节正文，已阻止保存以免串章。".to_string(),
        ));
        return save_state::SaveOutcome::Failed;
    }

    let content_json = tiptap::get_content_json();
    let content_plain = tiptap::get_content_plain();
    let word_count = tiptap::get_word_count() as i32;

    // 双保险：章节原本有正文，但桥接读到空文档，拒绝覆盖。
    if content_json.trim() == "{}" && content_plain.is_empty() && !chapter.content_plain.is_empty()
    {
        app_ctx.save_alert.set(Some(
            "编辑器未读到正文（可能尚未挂载），已阻止本次保存以免清空章节。".to_string(),
        ));
        return save_state::SaveOutcome::Failed;
    }

    let seq_at_save = app_ctx.edit_seq.get_untracked();
    app_ctx
        .save_status
        .set(crate::save_state::SaveStatus::Saving);

    chapter.content = content_json.clone();
    chapter.content_plain = content_plain.clone();
    chapter.word_count = word_count;
    let chapter_id = chapter.id.clone();

    let res = invoke_cmd("save_chapter_content")
        .arg("id", chapter_id)
        .arg("content", content_json)
        .arg("content_plain", content_plain)
        .arg("word_count", word_count)
        .send_unit()
        .await;

    let succeeded = res.is_ok();
    if let Err(err) = &res {
        web_sys::console::error_1(&format!("Failed to save chapter: {}", err).into());
    }

    // 保存成功后刷新「今日字数」（任务书 T11）并提交当前章节状态
    if succeeded {
        // 右栏章节列表的字数来自 chapters_map；只更新 current_chapter 会让侧栏
        // 一直显示旧字数，直到重新加载作品。
        let chapter_id = chapter.id.clone();
        let mut map = app_ctx.chapters_map.get_untracked();
        if let Some(header) = map.iter_mut().find(|h| h.id == chapter_id) {
            header.word_count = word_count;
        }
        app_ctx.chapters_map.set(map);
        app_ctx.current_chapter.set(Some(chapter));
        app_ctx.word_count.set(word_count as u32);
        if let Some(novel) = app_ctx.current_novel.get_untracked() {
            let novel_id = novel.id;
            leptos::task::spawn_local(async move {
                if let Ok(stat) = invoke_cmd("get_daily_stat")
                    .arg("novel_id", novel_id)
                    .send::<shared_types::DailyStat>()
                    .await
                {
                    app_ctx.today_net_words.set(stat.net_words);
                }
            });
        }
    }

    let edited_since = app_ctx.edit_seq.get_untracked() != seq_at_save;
    let outcome = save_state::resolve_save_outcome(succeeded, edited_since);
    app_ctx.save_status.set(outcome.status());

    outcome
}

#[component]
pub fn SaveButton(app_ctx: AppContext) -> impl IntoView {
    let save_status = move || app_ctx.save_status.get();
    let is_dirty = move || save_status().is_dirty();

    let title = move || match save_status() {
        SaveStatus::Dirty => "保存当前章节（有未保存修改，⌘S）",
        SaveStatus::Saving => "正在保存当前章节",
        SaveStatus::Error => "保存失败，点击重试",
        SaveStatus::Saved => "章节已保存（⌘S）",
    };

    view! {
        <button
            type="button"
            aria-label=title
            title=title
            class=move || {
                format!(
                    "w-7 h-7 rounded-md flex items-center justify-center border transition-colors cursor-pointer focus:outline-none focus-visible:ring-2 focus-visible:ring-[var(--accent-color)] {}",
                    if is_dirty() {
                        "bg-[var(--accent-soft)] border-[var(--accent-color)] text-[var(--accent-color)]"
                    } else if save_status() == SaveStatus::Saving {
                        "bg-[var(--surface-subtle)] border-[var(--border-color)] text-[var(--text-muted)] cursor-wait"
                    } else if save_status() == SaveStatus::Error {
                        "bg-[var(--surface-subtle)] border-[var(--danger-color)] text-[var(--danger-color)]"
                    } else {
                        "bg-[var(--surface-raised)] border-[var(--border-color)] text-[var(--text-secondary)] hover:bg-[var(--surface-subtle)] hover:text-[var(--text-primary)]"
                    }
                )
            }
            on:click=move |_| perform_save(app_ctx)
        >
            <IconSave class="w-3.5 h-3.5" />
            <span class="sr-only">{title}</span>
        </button>
    }
}
