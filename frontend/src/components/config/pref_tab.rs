use shared_types::settings_keys as keys;
use crate::components::config::app_settings::{read_setting, write_setting};
use crate::state::AppContext;
use leptos::prelude::*;

/// 「写作偏好」标签页。
///
/// 从原 config_modal.rs 拆出：该标签页的表单草稿与保存逻辑自成一体，
/// 与其他标签页无状态耦合。拆开后每个标签页各自持有状态，副作用范围收敛。
#[component]
pub fn PrefTab(app_ctx: AppContext) -> impl IntoView {
    // App Preferences state
    let theme = RwSignal::new("system".to_string());
    let background_style = RwSignal::new("liquid_glass".to_string());
    let background_motion = RwSignal::new("system".to_string());
    let transparency = RwSignal::new("system".to_string());
    let original_appearance = RwSignal::new(None::<(String, String, String, String)>);
    let font_size = RwSignal::new("16".to_string());
    let line_height = RwSignal::new("1.8".to_string());
    let auto_save_interval = RwSignal::new("30".to_string());
    // 保存章节后自动提炼（PRD §4.2 P1，默认关闭）
    let auto_extract = RwSignal::new(false);
    // 提炼成本与去重（T07）：parallel_4（默认）/ single_call；超长章节分块阈值
    let extraction_mode = RwSignal::new("parallel_4".to_string());
    let chunk_threshold = RwSignal::new("12000".to_string());
    // 冲突检测（T08）：前置检查开关、检查范围、置信度阈值
    let conflict_check_enabled = RwSignal::new(true);
    let conflict_scope = RwSignal::new("all".to_string());
    let conflict_threshold = RwSignal::new("0.6".to_string());
    let pref_status = RwSignal::new(String::new());
    let pref_failed = RwSignal::new(false);

    // 组件挂载时加载该标签页自己的偏好；原先由父组件 load_data 统一读取
    Effect::new(move |_| {
        leptos::task::spawn_local(async move {
            // Load Preferences
            if let Ok(Some(val)) = read_setting(keys::THEME).await {
                theme.set(val);
            }
            if let Ok(Some(val)) = read_setting(keys::UI_BACKGROUND_STYLE).await {
                background_style.set(val);
            }
            if let Ok(Some(val)) = read_setting(keys::UI_BACKGROUND_MOTION).await {
                background_motion.set(val);
            }
            if let Ok(Some(val)) = read_setting(keys::UI_TRANSPARENCY).await {
                transparency.set(val);
            }
            original_appearance.set(Some((
                theme.get_untracked(),
                background_style.get_untracked(),
                background_motion.get_untracked(),
                transparency.get_untracked(),
            )));
            if let Ok(Some(val)) = read_setting(keys::FONT_SIZE).await {
                font_size.set(val);
            }
            if let Ok(Some(val)) = read_setting(keys::LINE_HEIGHT).await {
                line_height.set(val);
            }
            if let Ok(Some(val)) = read_setting(keys::AUTO_SAVE_INTERVAL).await {
                auto_save_interval.set(val);
            }
            if let Ok(Some(val)) = read_setting(keys::AUTO_EXTRACT).await {
                auto_extract.set(val == "true" || val == "1");
            }
            if let Ok(Some(val)) = read_setting(keys::EXTRACTION_MODE).await {
                extraction_mode.set(val);
            }
            if let Ok(Some(val)) = read_setting(keys::EXTRACTION_CHUNK_THRESHOLD).await {
                chunk_threshold.set(val);
            }
            if let Ok(Some(val)) = read_setting(keys::CONFLICT_CHECK_ENABLED).await {
                conflict_check_enabled.set(val == "true" || val == "1");
            }
            if let Ok(Some(val)) = read_setting(keys::CONFLICT_CHECK_SCOPE).await {
                conflict_scope.set(val);
            }
            if let Ok(Some(val)) = read_setting(keys::CONFLICT_CONFIDENCE_THRESHOLD).await {
                conflict_threshold.set(val);
            }
        });
    });

    // 外观采用预览事务：切换标签或关闭设置而未保存时恢复原值。
    on_cleanup(move || {
        if let Some((old_theme, old_background, old_motion, old_transparency)) =
            original_appearance.get_untracked()
        {
            crate::theme::apply_theme(app_ctx, &old_theme);
            crate::bridge::theme::apply_background_preferences(
                &old_background,
                &old_motion,
                &old_transparency,
            );
        }
    });

    // Save Preferences
    let on_save_preferences = move |_| {
        pref_status.set("正在保存偏好设置...".to_string());
        pref_failed.set(false);
        let current_theme = theme.get();
        let current_background = background_style.get();
        let current_motion = background_motion.get();
        let current_transparency = transparency.get();
        let current_fs = font_size.get();
        let current_lh = line_height.get();
        let current_intv = auto_save_interval.get();
        let current_auto_extract = auto_extract.get();
        let current_mode = extraction_mode.get();
        let current_threshold = chunk_threshold.get();
        let current_conflict_enabled = conflict_check_enabled.get();
        let current_conflict_scope = conflict_scope.get();
        let current_conflict_threshold = conflict_threshold.get();

        leptos::task::spawn_local(async move {
            let mut failures: Vec<String> = Vec::new();
            if let Err(e) = write_setting(keys::THEME, current_theme.clone()).await {
                failures.push(format!("主题: {e}"));
            }
            if let Err(e) = write_setting(keys::UI_BACKGROUND_STYLE, current_background.clone()).await {
                failures.push(format!("背景: {e}"));
            }
            if let Err(e) = write_setting(keys::UI_BACKGROUND_MOTION, current_motion.clone()).await {
                failures.push(format!("背景动态: {e}"));
            }
            if let Err(e) = write_setting(keys::UI_TRANSPARENCY, current_transparency.clone()).await {
                failures.push(format!("透明度: {e}"));
            }
            if let Err(e) = write_setting(keys::FONT_SIZE, current_fs.clone()).await {
                failures.push(format!("字号: {e}"));
            }
            if let Err(e) = write_setting(keys::LINE_HEIGHT, current_lh.clone()).await {
                failures.push(format!("行高: {e}"));
            }
            if let Err(e) = write_setting(keys::AUTO_SAVE_INTERVAL, current_intv.clone()).await {
                failures.push(format!("自动保存: {e}"));
            }
            if let Err(e) = write_setting(
                keys::AUTO_EXTRACT,
                if current_auto_extract { "true".to_string() } else { "false".to_string() },
            )
            .await
            {
                failures.push(format!("自动提炼: {e}"));
            }
            if let Err(e) = write_setting(keys::EXTRACTION_MODE, current_mode).await {
                failures.push(format!("提炼模式: {e}"));
            }
            if let Err(e) = write_setting(keys::EXTRACTION_CHUNK_THRESHOLD, current_threshold).await {
                failures.push(format!("分块阈值: {e}"));
            }
            // 阈值在保存时夹到 [0,1]：写进 1.5 会让所有提示都被抑制，
            // 而作者以为自己只是「稍微严格一点」。
            let threshold_value = current_conflict_threshold
                .parse::<f32>()
                .unwrap_or(0.6)
                .clamp(0.0, 1.0);
            if let Err(e) = write_setting(
                keys::CONFLICT_CHECK_ENABLED,
                if current_conflict_enabled { "true".to_string() } else { "false".to_string() },
            )
            .await
            {
                failures.push(format!("冲突检测开关: {e}"));
            }
            if let Err(e) = write_setting(keys::CONFLICT_CHECK_SCOPE, current_conflict_scope).await {
                failures.push(format!("冲突检查范围: {e}"));
            }
            if let Err(e) = write_setting(
                keys::CONFLICT_CONFIDENCE_THRESHOLD,
                format!("{:.2}", threshold_value),
            )
            .await
            {
                failures.push(format!("冲突阈值: {e}"));
            }

            if !failures.is_empty() {
                pref_failed.set(true);
                pref_status.set(format!("偏好设置未保存：{}", failures.join("；")));
                if let Some((old_theme, old_background, old_motion, old_transparency)) =
                    original_appearance.get_untracked()
                {
                    crate::theme::apply_theme(app_ctx, &old_theme);
                    crate::bridge::theme::apply_background_preferences(
                        &old_background,
                        &old_motion,
                        &old_transparency,
                    );
                }
                return;
            }

            original_appearance.set(Some((
                current_theme.clone(),
                current_background.clone(),
                current_motion.clone(),
                current_transparency.clone(),
            )));
            crate::theme::apply_theme(app_ctx, &current_theme);
            crate::bridge::theme::apply_background_preferences(
                &current_background,
                &current_motion,
                &current_transparency,
            );
            let fs_num = current_fs.parse::<u32>().unwrap_or(16);
            app_ctx.font_size.set(fs_num);
            app_ctx.line_height.set(current_lh.clone());
            crate::bridge::theme::set_editor_style(fs_num, &current_lh);

            if let Ok(intv_num) = current_intv.parse::<u32>() {
                app_ctx.auto_save_interval.set(intv_num);
            }

            pref_status.set("✓ 偏好设置已更新并持久化！".to_string());
        });
    };

    view! {
        <div class="max-w-md space-y-5 text-xs text-[var(--text-secondary)]">
            <div class="space-y-2">
                <label class="font-semibold block text-[var(--text-primary)]">"外观主题"</label>
                <div class="grid grid-cols-2 sm:grid-cols-4 gap-2">
                    {crate::theme::THEME_OPTIONS
                        .iter()
                        .map(|(value, label)| {
                            let value = *value;
                            view! {
                                <button
                                    type="button"
                                    aria-pressed=move || theme.get() == value
                                    class=move || format!(
                                        "px-3 py-2.5 rounded-lg border text-center transition-colors cursor-pointer {}",
                                        if theme.get() == value {
                                            "border-[var(--accent-color)] bg-[var(--accent-soft)] text-[var(--text-primary)] font-semibold"
                                        } else {
                                            "border-[var(--border-color)] bg-[var(--surface-raised)] text-[var(--text-secondary)] hover:bg-[var(--surface-subtle)]"
                                        }
                                    )
                                    on:click=move |_| {
                                        theme.set(value.to_string());
                                        crate::bridge::theme::apply_appearance(
                                            value,
                                            &background_style.get_untracked(),
                                            &background_motion.get_untracked(),
                                            &transparency.get_untracked(),
                                        );
                                    }
                                >
                                    {*label}
                                </button>
                            }
                            .into_any()
                        })
                        .collect::<Vec<_>>()}
                </div>
            </div>
            <div class="space-y-2">
                <label class="font-semibold block text-[var(--text-primary)]">"背景效果"</label>
                <div class="grid grid-cols-1 sm:grid-cols-3 gap-2">
                    {[
                        ("liquid_glass", "液态玻璃", "低速流动环境光与轻盈层次"),
                        ("liquid_blur", "液态模糊", "静态柔焦与更高不透明度"),
                        ("solid", "纯净纯色", "关闭透明与背景效果"),
                    ].iter().map(|(value, label, description)| {
                        let value = *value;
                        view! {
                            <button
                                type="button"
                                aria-pressed=move || background_style.get() == value
                                class=move || format!(
                                    "rounded-xl border px-3 py-3 text-left transition-colors cursor-pointer {}",
                                    if background_style.get() == value {
                                        "border-[var(--accent-color)] bg-[var(--accent-soft)]"
                                    } else {
                                        "border-[var(--border-color)] bg-[var(--surface-raised)] hover:bg-[var(--surface-subtle)]"
                                    }
                                )
                                on:click=move |_| {
                                    background_style.set(value.to_string());
                                    crate::bridge::theme::apply_background_preferences(
                                        value,
                                        &background_motion.get_untracked(),
                                        &transparency.get_untracked(),
                                    );
                                }
                            >
                                <span class="block font-semibold text-[var(--text-primary)]">{*label}</span>
                                <span class="mt-1 block text-[11px] leading-4 text-[var(--text-muted)]">{*description}</span>
                            </button>
                        }.into_any()
                    }).collect::<Vec<_>>()}
                </div>
                <div class="grid grid-cols-1 sm:grid-cols-2 gap-3 pt-1">
                    <label class="space-y-1 block">
                        <span class="font-semibold block text-[var(--text-primary)]">"背景动态"</span>
                        <select
                            class="w-full p-2 rounded-lg border border-[var(--border-color)] bg-[var(--surface-raised)] text-[var(--text-primary)]"
                            on:change=move |ev| {
                                let value = event_target_value(&ev);
                                background_motion.set(value.clone());
                                crate::bridge::theme::apply_background_preferences(
                                    &background_style.get_untracked(), &value, &transparency.get_untracked(),
                                );
                            }
                        >
                            <option value="system" selected=move || background_motion.get() == "system">"跟随系统"</option>
                            <option value="on" selected=move || background_motion.get() == "on">"开启"</option>
                            <option value="off" selected=move || background_motion.get() == "off">"关闭"</option>
                        </select>
                    </label>
                    <label class="space-y-1 block">
                        <span class="font-semibold block text-[var(--text-primary)]">"透明度"</span>
                        <select
                            class="w-full p-2 rounded-lg border border-[var(--border-color)] bg-[var(--surface-raised)] text-[var(--text-primary)]"
                            on:change=move |ev| {
                                let value = event_target_value(&ev);
                                transparency.set(value.clone());
                                crate::bridge::theme::apply_background_preferences(
                                    &background_style.get_untracked(), &background_motion.get_untracked(), &value,
                                );
                            }
                        >
                            <option value="system" selected=move || transparency.get() == "system">"跟随系统"</option>
                            <option value="standard" selected=move || transparency.get() == "standard">"标准"</option>
                            <option value="reduced" selected=move || transparency.get() == "reduced">"降低"</option>
                        </select>
                    </label>
                </div>
            </div>
            <div class="space-y-1">
                <label class="font-semibold block text-[var(--text-primary)]">"正文字号 (px)"</label>
                <input
                    type="number"
                    class="w-full p-2 border border-[var(--border-color)] rounded bg-[var(--surface-raised)] text-[var(--text-primary)] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--focus-ring)]"
                    prop:value=move || font_size.get()
                    on:input=move |ev| font_size.set(event_target_value(&ev))
                />
            </div>
            <div class="space-y-1">
                <label class="font-semibold block text-[var(--text-primary)]">"正文行高"</label>
                <input
                    type="text"
                    class="w-full p-2 border border-[var(--border-color)] rounded bg-[var(--surface-raised)] text-[var(--text-primary)] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--focus-ring)]"
                    prop:value=move || line_height.get()
                    on:input=move |ev| line_height.set(event_target_value(&ev))
                />
            </div>
            <div class="space-y-1">
                <label class="font-semibold block text-[var(--text-primary)]">"自动保存间隔 (秒)"</label>
                <input
                    type="number"
                    class="w-full p-2 border border-[var(--border-color)] rounded bg-[var(--surface-raised)] text-[var(--text-primary)] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--focus-ring)]"
                    prop:value=move || auto_save_interval.get()
                    on:input=move |ev| auto_save_interval.set(event_target_value(&ev))
                />
            </div>
            <div class="flex items-start justify-between gap-4 p-3 rounded-lg border border-[var(--border-color)]">
                <div>
                    <label class="font-semibold block text-[var(--text-primary)]">"保存章节后自动提炼"</label>
                    <span class="text-[11px] text-[var(--text-muted)]">
                        "开启后，保存正文时后台静默提炼世界观 / 角色 / 剧情 / 章摘要候选；默认关闭，仅手动点「提炼本章」。"</span>
                </div>
                <input
                    type="checkbox"
                    class="w-4 h-4 mt-0.5 text-[var(--accent-color)] rounded cursor-pointer shrink-0"
                    prop:checked=move || auto_extract.get()
                    on:change=move |ev| auto_extract.set(event_target_checked(&ev))
                />
            </div>
            <div class="space-y-2 p-3 rounded-lg border border-[var(--border-color)]">
                <div class="flex items-start justify-between gap-4">
                    <div>
                        <label class="font-semibold block text-[var(--text-primary)]">"插入正文前检查设定冲突"</label>
                        <span class="text-[11px] text-[var(--text-muted)]">
                            "开启后，AI 生成的文字写入正文前会先对照设定检查；关闭后不再发起这类请求，文字直接插入。"</span>
                    </div>
                    <input
                        type="checkbox"
                        class="w-4 h-4 mt-0.5 text-[var(--accent-color)] rounded cursor-pointer shrink-0"
                        prop:checked=move || conflict_check_enabled.get()
                        on:change=move |ev| conflict_check_enabled.set(event_target_checked(&ev))
                    />
                </div>
                <div class="grid grid-cols-2 gap-4 pt-1">
                    <div>
                        <label class="font-semibold block mb-1 text-[var(--text-primary)]">"检查范围"</label>
                        <select
                            class="w-full p-2 border border-[var(--border-color)] rounded bg-[var(--surface-raised)] text-[var(--text-primary)] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--focus-ring)]"
                            on:change=move |ev| conflict_scope.set(event_target_value(&ev))
                        >
                            <option value="all" selected=move || conflict_scope.get() == "all">
                                "全部设定（默认）"
                            </option>
                            <option value="pinned" selected=move || conflict_scope.get() == "pinned">
                                "仅硬性设定（已标记「恒入」的条目）"
                            </option>
                        </select>
                        <span class="text-[11px] text-[var(--text-muted)]">
                            "「仅硬性设定」只看在设定面板标记为恒入的条目；没有标记时不会凭空发起检测。"</span>
                    </div>
                    <div>
                        <label class="font-semibold block mb-1 text-[var(--text-primary)]">"置信度阈值 (0–1)"</label>
                        <input
                            type="number"
                            min="0"
                            max="1"
                            step="0.05"
                            class="w-full p-2 border border-[var(--border-color)] rounded bg-[var(--surface-raised)] text-[var(--text-primary)] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--focus-ring)]"
                            prop:value=move || conflict_threshold.get()
                            on:input=move |ev| conflict_threshold.set(event_target_value(&ev))
                        />
                        <span class="text-[11px] text-[var(--text-muted)]">
                            "低于此值的结果不弹窗（默认 0.6）。模型未给出置信度时不按低置信处理。"</span>
                    </div>
                </div>
            </div>
            <div class="grid grid-cols-2 gap-4">
                <div>
                    <label class="font-semibold block mb-1 text-[var(--text-primary)]">"提炼模式"</label>
                    <select
                        class="w-full p-2 border border-[var(--border-color)] rounded bg-[var(--surface-raised)] text-[var(--text-primary)] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--focus-ring)]"
                        on:change=move |ev| extraction_mode.set(event_target_value(&ev))
                    >
                        <option value="parallel_4" selected=move || extraction_mode.get() == "parallel_4">
                            "并行四 Agent（默认，质量更稳）"
                        </option>
                        <option value="single_call" selected=move || extraction_mode.get() == "single_call">
                            "单次调用（省请求，长章节易截断）"
                        </option>
                    </select>
                    <span class="text-[11px] text-[var(--text-muted)]">
                        "并行四 Agent 分别提炼世界观 / 角色 / 剧情 / 章摘要；单次调用一次返回四类，省 3 次请求。"</span>
                </div>
                <div>
                    <label class="font-semibold block mb-1 text-[var(--text-primary)]">"章节分块阈值 (字符)"</label>
                    <input
                        type="number"
                        min="500"
                        class="w-full p-2 border border-[var(--border-color)] rounded bg-[var(--surface-raised)] text-[var(--text-primary)] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[color:var(--focus-ring)]"
                        prop:value=move || chunk_threshold.get()
                        on:input=move |ev| chunk_threshold.set(event_target_value(&ev))
                    />
                    <span class="text-[11px] text-[var(--text-muted)]">
                        "超过此长度的章节会按段落分块提炼后合并；默认 12000，低于 500 按默认处理。"</span>
                </div>
            </div>
            <button
                class="px-4 py-2 rounded-lg bg-[var(--accent-color)] hover:bg-[var(--accent-hover)] text-[var(--text-inverse)] font-medium transition-colors cursor-pointer"
                on:click=on_save_preferences
            >
                "保存写作偏好"
            </button>

            {move || if !pref_status.get().is_empty() {
                let class = if pref_failed.get() {
                    "p-3 rounded-lg border border-[var(--danger-border)] bg-[var(--danger-soft)] text-xs font-semibold text-[var(--danger-color)]"
                } else {
                    "p-3 rounded-lg border border-[var(--success-border)] bg-[var(--success-soft)] text-xs font-semibold text-[var(--success-color)]"
                };
                view! {
                    <div class=class role="status">{pref_status.get()}</div>
                }.into_any()
            } else {
                view! { <div></div> }.into_any()
            }}
        </div>
    }
}
