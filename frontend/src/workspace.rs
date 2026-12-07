//! 作品工作区的装载逻辑。
//!
//! 原先这段逻辑内联在 `app.rs` 的启动 Effect 里，只能跑一次。
//! 「切换作品」需要把同样的装载流程再跑一遍（换 novel → 载卷 → 载章 → 设置正文），
//! 因此提取为可复用函数，避免在 app.rs 里再抄一份。
//!
//! 涉及的命令与参数键名均与后端一致。

use crate::state::AppContext;
use crate::tauri_api::invoke_cmd;
use leptos::prelude::*;
use shared_types::{Chapter, ChapterHeader, Novel, Volume};

/// 清空当前工作区。
///
/// 切换作品后读取失败时使用：当前作品已经指向新作品，若继续保留旧作品的
/// 卷章与正文，用户会在「新作品标题 + 旧作品内容」的状态下写作。
/// 调用前作品管理器已确认当前章节没有未保存修改。
fn clear_workspace(app_ctx: AppContext) {
    app_ctx.volumes_list.set(Vec::new());
    app_ctx.current_volume.set(None);
    app_ctx.chapters_map.set(Vec::new());
    app_ctx.current_chapter.set(None);
    app_ctx.word_count.set(0);
    crate::bridge::tiptap::set_content("");
    crate::bridge::tiptap::set_editable(false);
    app_ctx.pending_editor_content.set(None);
    app_ctx.save_status.set(crate::save_state::SaveStatus::Saved);
}

/// 把一个作品装载为当前工作区：载入其卷、章节并选中第一卷第一章。
///
/// `ensure_content` 为真时，若该作品没有任何卷/章则自动创建初始卷章
/// （沿用启动时的行为，避免用户面对空白工作台）；切换作品时同样适用。
pub async fn load_novel_workspace(app_ctx: AppContext, novel: Novel, ensure_content: bool) {
    let novel_id = novel.id.clone();
    app_ctx.current_novel.set(Some(novel));

    // 载入卷。
    //
    // 关键：读取失败不能退化成「空作品」。旧实现用 unwrap_or_default，
    // 一次瞬时 IPC/DB 失败就会走下面的 ensure_content，自动创建
    // 「第一卷：起势 / 第一章：初现端倪」——用户的作品里凭空多出内容。
    let mut vols = match invoke_cmd("list_volumes")
        .arg("novel_id", novel_id.clone())
        .send::<Vec<Volume>>()
        .await
    {
        Ok(v) => v,
        Err(err) => {
            clear_workspace(app_ctx);
            app_ctx.save_alert.set(Some(format!(
                "读取卷列表失败，已停止加载以避免误建空卷：{err}"
            )));
            return;
        }
    };

    if vols.is_empty() && ensure_content {
        if let Ok(new_vol) = invoke_cmd("create_volume")
            .arg("novel_id", novel_id.clone())
            .arg("title", "第一卷：起势".to_string())
            .arg("summary", "".to_string())
            .send::<Volume>()
            .await
        {
            vols.push(new_vol);
        }
    }

    if vols.is_empty() {
        // 无卷：清空下游状态，避免残留上一个作品的章节
        app_ctx.volumes_list.set(Vec::new());
        app_ctx.current_volume.set(None);
        app_ctx.chapters_map.set(Vec::new());
        app_ctx.current_chapter.set(None);
        app_ctx.word_count.set(0);
        crate::bridge::tiptap::set_content("");
        crate::bridge::tiptap::set_editable(false);
        app_ctx.save_status.set(crate::save_state::SaveStatus::Saved);
        return;
    }


    let first_vol = vols[0].clone();
    let vol_id = first_vol.id.clone();
    app_ctx.volumes_list.set(vols);
    app_ctx.current_volume.set(Some(first_vol));

    // 载入该卷的章节。读取失败同样不能当成「空卷」去自动建章。
    let mut chs = match invoke_cmd("list_chapter_headers")
        .arg("volume_id", vol_id.clone())
        .send::<Vec<ChapterHeader>>()
        .await
    {
        Ok(v) => v,
        Err(err) => {
            clear_workspace(app_ctx);
            app_ctx.save_alert.set(Some(format!(
                "读取章节列表失败，已停止加载以避免误建空章：{err}"
            )));
            return;
        }
    };

    if chs.is_empty() && ensure_content {
        if let Ok(new_ch) = invoke_cmd("create_chapter")
            .arg("novel_id", novel_id.clone())
            .arg("volume_id", vol_id)
            .arg("title", "第一章：初现端倪".to_string())
            .arg("summary", "".to_string())
            .send::<Chapter>()
            .await
        {
            chs.push(ChapterHeader {
                id: new_ch.id.clone(),
                novel_id: new_ch.novel_id.clone(),
                volume_id: new_ch.volume_id.clone(),
                title: new_ch.title.clone(),
                summary: new_ch.summary.clone(),
                word_count: 0,
                status: new_ch.status.clone(),
                sort_order: new_ch.sort_order,
                updated_at: new_ch.updated_at.clone(),
                pov_character_id: None,
                story_time: None,
            });
            app_ctx.current_chapter.set(Some(new_ch.clone()));
            app_ctx.chapters_map.set(chs);
            // 新建章节内容为空，直接装载空文档并恢复可编辑
            if !crate::bridge::tiptap::set_content(&new_ch.content) {
                app_ctx.pending_editor_content.set(Some(new_ch.content.clone()));
            } else {
                app_ctx.pending_editor_content.set(None);
            }
            crate::bridge::tiptap::set_editable(true);
            app_ctx.word_count.set(0);
            app_ctx.save_status.set(crate::save_state::SaveStatus::Saved);
            return;
        }
    }

    if chs.is_empty() {
        app_ctx.chapters_map.set(Vec::new());
        app_ctx.current_chapter.set(None);
        app_ctx.word_count.set(0);
        crate::bridge::tiptap::set_content("");
        crate::bridge::tiptap::set_editable(false);
        app_ctx.save_status.set(crate::save_state::SaveStatus::Saved);
        return;
    }


    let first_header = chs[0].clone();
    app_ctx.chapters_map.set(chs);

    // 载入第一章正文
    match invoke_cmd("get_chapter")
        .arg("id", first_header.id)
        .send::<Option<Chapter>>()
        .await
    {
        Ok(Some(full_ch)) => {
            let loaded_by_editor = crate::bridge::tiptap::set_content(&full_ch.content);
            if !loaded_by_editor {
                app_ctx.pending_editor_content.set(Some(full_ch.content.clone()));
                // 区分两种失败：编辑器未挂载时只记 pending 等挂载后回放；
                // 正文格式无法识别时 content_load_error 有值 —— 立刻告警，
                // pending 会拦住保存，原文保留在数据库中不被空文档覆盖。
                if let Some(err) = crate::bridge::tiptap::content_load_error() {
                    app_ctx.save_alert.set(Some(format!(
                        "{err} 已阻止覆盖保存，原文仍保存在数据库中。"
                    )));
                }
            } else {
                app_ctx.pending_editor_content.set(None);
            }
            crate::bridge::tiptap::set_editable(true);
            // 历史 HTML 章节的 DB word_count 是旧口径；编辑器装载后必须用
            // 编辑器重算值，否则状态栏会先显示旧值、首次输入再跳变。
            app_ctx.word_count.set(if loaded_by_editor {
                crate::bridge::tiptap::get_word_count()
            } else {
                full_ch.word_count as u32
            });
            app_ctx.save_status.set(crate::save_state::SaveStatus::Saved);
            app_ctx.current_chapter.set(Some(full_ch));
        }
        Ok(None) => {
            app_ctx
                .save_alert
                .set(Some("目标章节不存在或已被删除".to_string()));
        }
        Err(err) => {
            app_ctx
                .save_alert
                .set(Some(format!("读取章节正文失败：{err}")));
        }
    }
}

/// 重新拉取作品列表并写入 `novels_list`。
pub async fn refresh_novels_list(app_ctx: AppContext) -> Vec<Novel> {
    let novels = crate::tauri_api::invoke_no_args::<Vec<Novel>>("list_novels")
        .await
        .unwrap_or_default();
    app_ctx.novels_list.set(novels.clone());
    novels
}
