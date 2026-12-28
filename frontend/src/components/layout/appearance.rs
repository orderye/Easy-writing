use crate::components::config::app_settings::read_setting;
use crate::state::AppContext;
use leptos::prelude::*;
use shared_types::settings_keys as keys;

/// 启动时恢复本机外观偏好。视觉背景由 CSS 的 body 背景层渲染，
/// 这里只负责读取设置和系统监听，避免每个业务组件各自管理外观。
#[component]
pub fn AppearanceController(app_ctx: AppContext) -> impl IntoView {
    Effect::new(move |_| {
        crate::bridge::theme::setup_appearance_listener();
        leptos::task::spawn_local(async move {
            let background_style = read_setting(keys::UI_BACKGROUND_STYLE)
                .await
                .ok()
                .flatten()
                .unwrap_or_else(|| "liquid_glass".to_string());
            let background_motion = read_setting(keys::UI_BACKGROUND_MOTION)
                .await
                .ok()
                .flatten()
                .unwrap_or_else(|| "system".to_string());
            let transparency = read_setting(keys::UI_TRANSPARENCY)
                .await
                .ok()
                .flatten()
                .unwrap_or_else(|| "system".to_string());
            crate::bridge::theme::apply_appearance(
                &app_ctx.theme.get_untracked(),
                &background_style,
                &background_motion,
                &transparency,
            );
        });
    });

    view! {
        <div class="folio-wallpaper-stack" aria-hidden="true">
            <div class="folio-wallpaper-layer folio-wallpaper-layer--seascape"></div>
            <div class="folio-wallpaper-layer folio-wallpaper-layer--sunset"></div>
            <div class="folio-wallpaper-vignette"></div>
        </div>
    }
}
