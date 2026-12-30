//! 主题的唯一写入口。
//!
//! 以前主题在启动页、偏好页、命令面板、快速切换四处各写一遍：
//! 有的只改 context，有的改 context + localStorage，有的再写 DB，
//! 结果 UI 显示的主题与实际持久化的值可能不一致。
//!
//! 约定：
//! - `apply_theme`：只应用 UI（启动时读 DB 后调用，不回写）；
//! - `set_theme`：应用 UI + 持久化到 `app_setting`，供所有用户操作使用；
//! - `cycle_theme`：快速切换的唯一循环顺序。

use crate::state::AppContext;
use leptos::prelude::*;
use crate::tauri_api::invoke_cmd;

pub const THEME_SYSTEM: &str = "system";
pub const THEME_LIGHT: &str = "light";
pub const THEME_DARK: &str = "dark";
pub const THEME_SEPIA: &str = "sepia";

pub const THEME_OPTIONS: &[(&str, &str)] = &[
    (THEME_SYSTEM, "🌓 跟随系统"),
    (THEME_LIGHT, "☀️ 浅色模式"),
    (THEME_DARK, "🌙 深色模式"),
    (THEME_SEPIA, "📜 护眼米色"),
];

pub fn apply_theme(app_ctx: AppContext, theme: &str) {
    app_ctx.theme.set(theme.to_string());
    crate::bridge::theme::apply_app_theme(theme);
}

/// 用户主动切主题：应用 UI 并写入 `app_setting`。
pub fn set_theme(app_ctx: AppContext, theme: &str) {
    apply_theme(app_ctx, theme);
    let value = theme.to_string();
    leptos::task::spawn_local(async move {
        let _ = invoke_cmd("set_app_setting")
            .arg("key", shared_types::settings_keys::THEME.to_string())
            .arg("value", value)
            .send_unit()
            .await;
    });
}

pub fn cycle_theme(app_ctx: AppContext) {
    let next = match app_ctx.theme.get_untracked().as_str() {
        THEME_DARK => THEME_LIGHT,
        THEME_LIGHT => THEME_SEPIA,
        THEME_SEPIA => THEME_SYSTEM,
        _ => THEME_DARK,
    };
    set_theme(app_ctx, next);
}

#[allow(dead_code)]
pub fn theme_label(theme: &str) -> &'static str {
    match theme {
        THEME_LIGHT => "☀️ 亮色模式",
        THEME_DARK => "🌙 暗色模式",
        THEME_SEPIA => "📜 护眼模式",
        _ => "🌓 系统主题",
    }
}
