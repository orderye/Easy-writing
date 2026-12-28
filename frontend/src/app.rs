use crate::bridge::theme::{set_editor_style, setup_theme_listener};
use crate::components::layout::app_shell::AppShell;
use crate::components::layout::appearance::AppearanceController;
use crate::state::AppContext;
use crate::tauri_api::{invoke_cmd, invoke_no_args};
use leptos::prelude::*;
use shared_types::{settings_keys as keys, DeviceStateInfo, MissingKeyInfo, Novel};

#[component]
pub fn App() -> impl IntoView {
    let app_ctx = AppContext::new();

    // Startup bootstrap logic
    Effect::new(move |_| {
        setup_theme_listener();

        leptos::task::spawn_local(async move {
            // Load application preferences
            let theme_val = invoke_cmd("get_app_setting")
                .arg("key", keys::THEME.to_string())
                .send::<Option<String>>()
                .await
                .ok()
                .flatten()
                .unwrap_or_else(|| crate::theme::THEME_DARK.to_string());
            crate::theme::apply_theme(app_ctx, &theme_val);

            // Restore Folio glass mode & classical oil painting wallpaper
            let glass = crate::bridge::theme::read_glass_mode();
            app_ctx.glass_mode.set(glass.clone());
            crate::bridge::theme::apply_glass_mode(&glass);

            let wp = crate::bridge::theme::read_wallpaper();
            app_ctx.wallpaper.set(wp.clone());
            crate::bridge::theme::apply_wallpaper(&wp);

            let mut fs_val: u32 = 16;
            if let Ok(Some(fs)) = invoke_cmd("get_app_setting")
                .arg("key", keys::FONT_SIZE.to_string())
                .send::<Option<String>>()
                .await
            {
                if let Ok(parsed) = fs.parse::<u32>() {
                    fs_val = parsed;
                    app_ctx.font_size.set(parsed);
                }
            }

            let mut lh_val = "1.8".to_string();
            if let Ok(Some(lh)) = invoke_cmd("get_app_setting")
                .arg("key", keys::LINE_HEIGHT.to_string())
                .send::<Option<String>>()
                .await
            {
                if !lh.trim().is_empty() {
                    lh_val = lh.clone();
                    app_ctx.line_height.set(lh);
                }
            }

            if let Ok(dir) = invoke_no_args::<String>("get_app_data_dir").await {
                crate::bridge::tiptap::set_app_data_dir(&dir);
            }

            // 钥匙串体检：换设备后本机钥匙串里往往没有那些密钥。
            // 结果交给设置页显示「缺少密钥」徽标，而不是让作者在
            // 「网络错误」里查错方向。
            if let Ok(missing) =
                invoke_no_args::<Vec<MissingKeyInfo>>("check_missing_keys").await
            {
                app_ctx.missing_keys.set(missing);
            }

            // 跨设备同步状态：本机设备身份 + 上次退出时因冲突而跳过的提示。
            //
            // 退出应用时的静默同步遇到冲突会跳过而不是弹窗（弹窗会把
            // 「关掉应用」变成「必须先处理冲突」），所以提示记在设备状态里，
            // 这里在启动时取出来交给顶部的提示条。
            if let Ok(state) = invoke_no_args::<DeviceStateInfo>("sync_get_device_state").await {
                app_ctx.pending_sync_notice.set(state.pending_notice.clone());
                app_ctx.device_state.set(Some(state));
            }
            set_editor_style(fs_val, &lh_val);

            if let Ok(Some(interval)) = invoke_cmd("get_app_setting")
                .arg("key", keys::AUTO_SAVE_INTERVAL.to_string())
                .send::<Option<String>>()
                .await
            {
                if let Ok(parsed) = interval.parse::<u32>() {
                    app_ctx.auto_save_interval.set(parsed);
                }
            }

            // Load novels and initial data
            match invoke_no_args::<Vec<Novel>>("list_novels").await {
                Ok(novels) => {
                    if novels.is_empty() {
                        // Create initial novel and bootstrap workspace via shared loader
                        if let Ok(new_novel) = invoke_cmd("create_novel")
                            .arg("title", "未命名长篇小说".to_string())
                            .arg("synopsis", "".to_string())
                            .send::<Novel>()
                            .await
                        {
                            app_ctx.novels_list.set(vec![new_novel.clone()]);
                            crate::workspace::load_novel_workspace(app_ctx, new_novel, true).await;
                        }
                    } else {
                        let first_novel = novels[0].clone();
                        app_ctx.novels_list.set(novels);
                        crate::workspace::load_novel_workspace(app_ctx, first_novel, true).await;
                    }
                }
                Err(err) => {
                    web_sys::console::warn_1(
                        &format!("Running outside of Tauri or failed to list novels: {}", err)
                            .into(),
                    );
                }
            }
        });
    });

    view! {
        <AppearanceController app_ctx=app_ctx />
        <AppShell app_ctx=app_ctx />
    }
}
