use crate::components::common::modal::ModalShell;
use crate::components::config::agent_tab::AgentTab;
use crate::components::config::app_settings::{read_setting, write_setting};
use crate::components::config::pref_tab::PrefTab;
use crate::components::config::prompt_tab::PromptTab;
use crate::components::config::webdav_tab::WebdavTab;
use crate::state::AppContext;
use crate::tauri_api::{invoke_cmd, invoke_no_args};
use leptos::prelude::*;
use shared_types::settings_keys as keys;
use shared_types::{
    Agent, AppUpdateInfo, GenerationParams, LlmProfile, PromptTemplate, RemoteModel,
};

/// 把 llm_profile.params 里的生成参数渲染成一行摘要文案（PRD §5.1 P0）。
fn gen_params_summary(params_json: &str) -> String {
    let params = GenerationParams::parse_from_str(params_json);
    if params.is_empty() {
        return "生成参数：接口默认（temperature / 最大输出长度 / 上下文窗口 / 流式均未覆盖）"
            .to_string();
    }

    let temp = params
        .temperature
        .map(|t| t.to_string())
        .unwrap_or_else(|| "默认".to_string());
    let max_tokens = params
        .max_tokens
        .map(|m| m.to_string())
        .unwrap_or_else(|| "默认".to_string());
    let context_window = params
        .context_window
        .map(|c| c.to_string())
        .unwrap_or_else(|| "默认".to_string());
    let stream = params.stream.unwrap_or(true);

    format!(
        "生成参数：temperature {} · 最大输出长度 {} · 上下文窗口 {} · {}",
        temp,
        max_tokens,
        context_window,
        if stream {
            "流式输出"
        } else {
            "一次性返回"
        }
    )
}

#[component]
pub fn ConfigModal(is_open: RwSignal<bool>, app_ctx: AppContext) -> impl IntoView {
    // 标签页状态提到 AppContext：跨设备冲突提示条需要跳到「WebDAV 整库同步」页。
    let active_tab = app_ctx.config_active_tab; // "llm" | "agent" | "prompt" | "webdav" | "pref"
    let profiles = RwSignal::new(Vec::<LlmProfile>::new());
    let agents = RwSignal::new(Vec::<Agent>::new());
    let prompt_templates = RwSignal::new(Vec::<PromptTemplate>::new());

    // New profile form state
    let form_name = RwSignal::new(String::new());
    let form_protocol = RwSignal::new("openai".to_string());
    let form_base_url = RwSignal::new("https://api.openai.com/v1".to_string());
    let form_model = RwSignal::new("gpt-4o".to_string());
    let form_api_key = RwSignal::new(String::new());

    // 生成参数（PRD §5.1 P0）：temperature、最大输出长度、是否流式
    let form_temperature = RwSignal::new(String::new());
    let form_max_tokens = RwSignal::new(String::new());
    let form_stream = RwSignal::new(true);
    // 上下文窗口（T06）：决定装配进 prompt 的设定预算
    let form_context_window = RwSignal::new(String::new());

    // 「拉取模型列表」（PRD §5.1 P0）
    let remote_models = RwSignal::new(Vec::<RemoteModel>::new());
    let is_fetching_models = RwSignal::new(false);

    // 编辑已有配置时的生成参数（进入编辑态后展示）
    let editing_id = RwSignal::new(Option::<String>::None);
    let edit_temperature = RwSignal::new(String::new());
    let edit_max_tokens = RwSignal::new(String::new());
    let edit_stream = RwSignal::new(true);
    let edit_context_window = RwSignal::new(String::new());

    let test_status = RwSignal::new(String::new());

    // App Update state
    let auto_check_update = RwSignal::new(true);
    let custom_update_url = RwSignal::new(String::new());
    let update_status_msg = RwSignal::new(String::new());
    let last_check_time_str = RwSignal::new(String::new());

    let load_data = move || {
        leptos::task::spawn_local(async move {
            if let Ok(list) = invoke_no_args::<Vec<LlmProfile>>("list_llm_profiles").await {
                profiles.set(list);
            }
            if let Ok(list) = invoke_no_args::<Vec<Agent>>("list_agents").await {
                agents.set(list);
            }

            // Load Prompt Templates
            if let Ok(list) = invoke_no_args::<Vec<PromptTemplate>>("list_prompt_templates").await {
                prompt_templates.set(list);
            }

            // Load Update Preferences
            if let Ok(Some(val)) = read_setting(keys::AUTO_CHECK_UPDATE).await {
                auto_check_update.set(val != "false");
            }
            if let Ok(Some(val)) = read_setting(keys::UPDATE_CHECK_URL).await {
                custom_update_url.set(val);
            }
            if let Ok(Some(val)) = read_setting(keys::LAST_UPDATE_CHECK_TIME).await {
                last_check_time_str.set(val);
            }
        });
    };

    Effect::new(move |_| {
        if is_open.get() {
            load_data();
        }
    });

    // 把表单里的可选数字解析为 Option，空字符串表示「未设置 / 使用默认」
    let parse_opt_f32 = |raw: String| -> Result<Option<f32>, String> {
        let t = raw.trim();
        if t.is_empty() {
            Ok(None)
        } else {
            t.parse::<f32>()
                .map(Some)
                .map_err(|_| "temperature 需为 0 ~ 2 之间的数字".to_string())
        }
    };
    let parse_opt_u32 = |raw: String, field: &str| -> Result<Option<u32>, String> {
        let t = raw.trim();
        if t.is_empty() {
            Ok(None)
        } else {
            t.parse::<u32>()
                .map(Some)
                .map_err(|_| format!("{}需为正整数", field))
        }
    };

    let on_add_profile = move |_| {
        let key_val = form_api_key.get().trim().to_string();
        if key_val.is_empty() {
            test_status.set(
                "✕ 拦截提示：未填写 API Key 密钥，请输入以 sk- 开头的有效密钥后再保存配置"
                    .to_string(),
            );
            return;
        }

        let temperature = match parse_opt_f32(form_temperature.get()) {
            Ok(v) => v,
            Err(msg) => {
                test_status.set(format!("✕ {}", msg));
                return;
            }
        };
        let max_tokens = match parse_opt_u32(form_max_tokens.get(), "最大输出长度") {
            Ok(v) => v,
            Err(msg) => {
                test_status.set(format!("✕ {}", msg));
                return;
            }
        };
        let context_window = match parse_opt_u32(form_context_window.get(), "上下文窗口") {
            Ok(v) => v,
            Err(msg) => {
                test_status.set(format!("✕ {}", msg));
                return;
            }
        };

        leptos::task::spawn_local(async move {
            let res = invoke_cmd("create_llm_profile")
                .arg("name", form_name.get())
                .arg("protocol", form_protocol.get())
                .arg("base_url", form_base_url.get())
                .arg("model", form_model.get())
                .arg("api_key", form_api_key.get())
                .arg("is_default", profiles.get().is_empty())
                .opt("temperature", temperature)
                .opt("max_tokens", max_tokens)
                .opt("stream", Some(form_stream.get()))
                .opt("context_window", context_window)
                .send::<LlmProfile>()
                .await;

            match res {
                Ok(new_p) => {
                    let mut list = profiles.get();
                    list.push(new_p);
                    profiles.set(list);

                    form_name.set(String::new());
                    form_api_key.set(String::new());
                    form_temperature.set(String::new());
                    form_max_tokens.set(String::new());
                    form_context_window.set(String::new());
                    form_stream.set(true);
                    remote_models.set(Vec::new());
                    test_status.set(
                        "✓ 接口配置已保存至钥匙串，可点击上方「测试连接」验证连通性".to_string(),
                    );
                }
                Err(err) => {
                    test_status.set(format!("✕ 保存失败: {}", err));
                }
            }
        });
    };

    // 「拉取模型列表」：用当前表单的协议 / Base URL / API Key 拉取远端可用模型
    let on_fetch_models = move |_| {
        is_fetching_models.set(true);
        test_status.set("正在拉取模型列表...".to_string());

        let protocol = form_protocol.get();
        let base_url = form_base_url.get();
        let key = form_api_key.get().trim().to_string();
        let api_key = if key.is_empty() { None } else { Some(key) };

        leptos::task::spawn_local(async move {
            let res = invoke_cmd("fetch_remote_models")
                .arg("protocol", protocol)
                .arg("base_url", base_url)
                .opt("api_key", api_key)
                .opt("profile_id", None::<String>)
                .send::<Vec<RemoteModel>>()
                .await;

            match res {
                Ok(list) => {
                    let n = list.len();
                    remote_models.set(list);
                    test_status.set(format!("✓ 已拉取到 {} 个可用模型，点击下方列表即可选用", n));
                }
                Err(err) => {
                    remote_models.set(Vec::new());
                    test_status.set(format!("✕ 拉取模型列表失败: {}", err));
                }
            }
            is_fetching_models.set(false);
        });
    };

    // 保存已有配置的生成参数（PRD §5.1 P0）
    let on_save_profile_params = move |profile: LlmProfile| {
        let temperature = match parse_opt_f32(edit_temperature.get()) {
            Ok(v) => v,
            Err(msg) => {
                test_status.set(format!("✕ {}", msg));
                return;
            }
        };
        let max_tokens = match parse_opt_u32(edit_max_tokens.get(), "最大输出长度") {
            Ok(v) => v,
            Err(msg) => {
                test_status.set(format!("✕ {}", msg));
                return;
            }
        };
        let context_window = match parse_opt_u32(edit_context_window.get(), "上下文窗口") {
            Ok(v) => v,
            Err(msg) => {
                test_status.set(format!("✕ {}", msg));
                return;
            }
        };

        let stream = Some(edit_stream.get());
        leptos::task::spawn_local(async move {
            let res = invoke_cmd("update_llm_profile")
                .arg("id", profile.id.clone())
                .arg("name", profile.name.clone())
                .arg("protocol", profile.protocol.clone())
                .arg("base_url", profile.base_url.clone())
                .arg("model", profile.model.clone())
                .arg("is_default", profile.is_default)
                .opt("temperature", temperature)
                .opt("max_tokens", max_tokens)
                .opt("stream", stream)
                .opt("context_window", context_window)
                .send::<LlmProfile>()
                .await;

            match res {
                Ok(updated) => {
                    let mut list = profiles.get();
                    if let Some(slot) = list.iter_mut().find(|p| p.id == updated.id) {
                        *slot = updated.clone();
                    }
                    profiles.set(list);
                    editing_id.set(None);
                    test_status.set("✓ 生成参数已保存，后续调用该接口时立即生效".to_string());
                }
                Err(err) => {
                    test_status.set(format!("✕ 保存生成参数失败: {}", err));
                }
            }
        });
    };

    let on_delete_profile = move |id: String| {
        let p_id = id.clone();
        leptos::task::spawn_local(async move {
            let _ = invoke_cmd("delete_llm_profile")
                .arg("id", p_id.clone())
                .send_unit()
                .await;
            let mut list = profiles.get();
            list.retain(|p| p.id != p_id);
            profiles.set(list);
        });
    };

    let on_test_profile = move |id: String| {
        test_status.set("正在测试连接...".to_string());
        leptos::task::spawn_local(async move {
            let res = invoke_cmd("test_llm_connection")
                .arg("profile_id", id)
                .send_unit()
                .await;
            match res {
                Ok(_) => test_status.set("✓ 连接成功！模型接口响应正常".to_string()),
                Err(err) => test_status.set(format!("✕ 连接失败: {}", err)),
            }
        });
    };

    let on_check_update_now = move |_| {
        app_ctx.is_checking_update.set(true);
        update_status_msg.set("正在连接远程版本源检查更新...".to_string());
        leptos::task::spawn_local(async move {
            let res = invoke_cmd("check_app_update")
                .arg("force", true)
                .send::<AppUpdateInfo>()
                .await;
            app_ctx.is_checking_update.set(false);
            match res {
                Ok(info) => {
                    if info.has_update {
                        update_status_msg.set(format!(
                            "🎉 发现新版本 v{}！已为您打开更新详情",
                            info.latest_version
                        ));
                        app_ctx.available_update.set(Some(info));
                        app_ctx.has_update_badge.set(true);
                        app_ctx.is_update_modal_open.set(true);
                    } else {
                        update_status_msg.set(format!(
                            "✓ 当前已是最新版本 (v{})，暂无新版本发布",
                            info.current_version
                        ));
                    }
                }
                Err(e) => {
                    update_status_msg.set(format!("✕ 检查更新失败：{}", e));
                }
            }
        });
    };

    let on_save_update_settings = move |_| {
        let is_auto = auto_check_update.get();
        let custom_url = custom_update_url.get().trim().to_string();
        leptos::task::spawn_local(async move {
            let _ = write_setting(
                keys::AUTO_CHECK_UPDATE,
                if is_auto {
                    "true".to_string()
                } else {
                    "false".to_string()
                },
            )
            .await;
            let _ = write_setting(keys::UPDATE_CHECK_URL, custom_url).await;
            update_status_msg.set("✓ 更新检测设置已保存！".to_string());
        });
    };

    let on_open_external = move |url: String| {
        leptos::task::spawn_local(async move {
            let _ = invoke_cmd("open_external_url")
                .arg("url", url)
                .send_unit()
                .await;
        });
    };

    view! {
    {move || {
    if is_open.get() {
    let tab = active_tab.get();
    view! {
    <ModalShell on_close=Callback::new(move |_| is_open.set(false)) overlay="bg-black/40 backdrop-blur-xs items-center justify-center z-50 p-3 sm:p-6 select-none">
    <div class="surface-modal rounded-xl shadow-2xl max-w-4xl w-full max-h-[calc(100dvh-1.5rem)] sm:max-h-[calc(100dvh-3rem)] h-[min(650px,calc(100dvh-1.5rem))] sm:h-[min(650px,calc(100dvh-3rem))] border border-[var(--border-color)] overflow-hidden flex flex-col animate-in fade-in zoom-in-95">
    // Header
    <div class="shrink-0 px-4 sm:px-6 py-4 border-b border-[var(--border-color)] flex flex-wrap items-center justify-between gap-3 surface-subtle">
    <div class="flex items-center gap-2.5">
    <span class="text-xl">"⚙️"</span>
    <h3 class="font-bold text-base text-[var(--text-primary)]">"工作台系统设置"</h3>
    </div>
    <button
    class="text-[var(--text-muted)] hover:text-[var(--text-secondary)] font-mono text-xl cursor-pointer"
    on:click=move |_| is_open.set(false)
    >
    "✕"
    </button>
    </div>

    // Tab navigation
    <div class="shrink-0 min-w-0 flex overflow-x-auto overscroll-x-contain border-b border-[var(--border-color)] surface-subtle text-xs font-semibold text-[var(--text-secondary)] px-2 sm:px-4" role="tablist" aria-label="系统设置分类">
    <button
    class=format!("shrink-0 whitespace-nowrap py-3 px-3 sm:px-4 border-b-2 transition-colors cursor-pointer flex items-center gap-1.5 {}", if tab == "llm" { "border-[var(--border-color)] text-[var(--accent-color)] surface-raised" } else { "border-transparent hover:text-[var(--text-primary)]" })
    role="tab"
                                        aria-selected=move || active_tab.get() == "llm"
                                        on:click=move |_| active_tab.set("llm".to_string())
    >
    <span>"大模型 API 接口"</span>
    {move || if app_ctx.missing_keys.get().iter().any(|k| k.scope == "llm_profile") {
    view! { <span class="px-1.5 py-0.2 rounded-full text-[9px] bg-[var(--danger-color)] text-white font-bold leading-none">"缺密钥"</span> }.into_any()
    } else {
    view! { <div></div> }.into_any()
    }}
    </button>
    <button
    class=format!("shrink-0 whitespace-nowrap py-3 px-3 sm:px-4 border-b-2 transition-colors cursor-pointer {}", if tab == "agent" { "border-[var(--border-color)] text-[var(--accent-color)] surface-raised" } else { "border-transparent hover:text-[var(--text-primary)]" })
    role="tab"
                                        aria-selected=move || active_tab.get() == "agent"
                                        on:click=move |_| active_tab.set("agent".to_string())
    >
    "多 Agent 接口绑定"
    </button>
    <button
    class=format!("shrink-0 whitespace-nowrap py-3 px-3 sm:px-4 border-b-2 transition-colors cursor-pointer {}", if tab == "prompt" { "border-[var(--border-color)] text-[var(--accent-color)] surface-raised" } else { "border-transparent hover:text-[var(--text-primary)]" })
    role="tab"
                                        aria-selected=move || active_tab.get() == "prompt"
                                        on:click=move |_| active_tab.set("prompt".to_string())
    >
    "修饰提示词模板"
    </button>
    <button
    class=format!("shrink-0 whitespace-nowrap py-3 px-3 sm:px-4 border-b-2 transition-colors cursor-pointer flex items-center gap-1.5 {}", if tab == "webdav" { "border-[var(--border-color)] text-[var(--accent-color)] surface-raised" } else { "border-transparent hover:text-[var(--text-primary)]" })
    role="tab"
                                        aria-selected=move || active_tab.get() == "webdav"
                                        on:click=move |_| active_tab.set("webdav".to_string())
    >
    <span>"WebDAV 整库同步"</span>
    {move || if app_ctx.missing_keys.get().iter().any(|k| k.scope == "webdav") {
    view! { <span class="px-1.5 py-0.2 rounded-full text-[9px] bg-[var(--danger-color)] text-white font-bold leading-none">"缺密钥"</span> }.into_any()
    } else {
    view! { <div></div> }.into_any()
    }}
    </button>
    <button
    class=format!("shrink-0 whitespace-nowrap py-3 px-3 sm:px-4 border-b-2 transition-colors cursor-pointer {}", if tab == "pref" { "border-[var(--border-color)] text-[var(--accent-color)] surface-raised" } else { "border-transparent hover:text-[var(--text-primary)]" })
    role="tab"
                                        aria-selected=move || active_tab.get() == "pref"
                                        on:click=move |_| active_tab.set("pref".to_string())
    >
    "写作偏好"
    </button>
    <button
    class=format!("shrink-0 whitespace-nowrap py-3 px-3 sm:px-4 border-b-2 transition-colors cursor-pointer flex items-center gap-1.5 {}", if tab == "update" { "border-[var(--border-color)] text-[var(--accent-color)] surface-raised" } else { "border-transparent hover:text-[var(--text-primary)]" })
    role="tab"
                                        aria-selected=move || active_tab.get() == "update"
                                        on:click=move |_| active_tab.set("update".to_string())
    >
    <span>"关于与更新"</span>
    {move || if app_ctx.has_update_badge.get() {
    view! { <span class="px-1.5 py-0.2 rounded-full text-[9px] bg-[var(--danger-color)] text-white font-bold leading-none animate-pulse">"新版"</span> }.into_any()
    } else {
    view! { <span></span> }.into_any()
    }}
    </button>
    </div>

    // Tab contents
    <div class="min-h-0 min-w-0 flex-1 overflow-y-auto overscroll-contain p-4 sm:p-6 surface-modal" role="tabpanel">
    {move || match tab.as_str() {
    "agent" => view! { <AgentTab agents=agents /> }.into_any(),

    "prompt" => view! { <PromptTab prompt_templates=prompt_templates /> }.into_any(),

    "webdav" => view! { <WebdavTab app_ctx=app_ctx /> }.into_any(),
    "pref" => view! { <PrefTab app_ctx=app_ctx /> }.into_any(),

    "update" => view! {
    <div class="space-y-4 sm:space-y-6 max-w-2xl">
    // Software Branding & Version Info Card
    <div class="flex items-center gap-4 p-4 rounded-xl surface-subtle border border-[var(--border-color)]">
    <div class="w-14 h-14 rounded-2xl bg-[var(--accent-color)] flex items-center justify-center text-2xl text-white shadow-md shrink-0">
    "✍️"
    </div>
    <div class="space-y-1">
    <div class="flex items-center gap-2">
    <h4 class="font-bold text-sm text-[var(--text-primary)]">"Easy-writing · 小说工作台"</h4>
    <span class="px-2 py-0.5 rounded-full text-[10px] font-mono bg-[var(--surface-subtle)] text-[var(--accent-color)] font-semibold border border-[var(--border-color)]">
    {concat!("v", env!("CARGO_PKG_VERSION"))}
    </span>
    </div>
    <p class="text-xs text-[var(--text-muted)]">
    "面向中长篇连载小说作者的专业级本地离线写作工作台 · AI 辅助提炼与设定协同"
    </p>
    </div>
    </div>

    // Update Actions & Status Card
    <div class="p-4 rounded-xl border border-[var(--border-color)] space-y-4 surface-raised">
    <div class="flex flex-wrap items-center justify-between">
    <div>
    <h5 class="font-bold text-xs text-[var(--text-primary)]">"版本在线更新检查"</h5>
    <p class="text-[11px] text-[var(--text-muted)]">
    {move || {
    let time = last_check_time_str.get();
    if time.is_empty() {
    "尚未检查过更新".to_string()
    } else {
    format!("上次检测时间：{}", time.chars().take(19).collect::<String>().replace('T', " "))
    }
    }}
    </p>
    </div>
    <button
    class=move || {
    format!(
    "px-3.5 py-1.5 rounded-lg text-xs font-semibold shadow-xs transition-colors flex items-center gap-1.5 cursor-pointer {}",
    if app_ctx.is_checking_update.get() {
    "surface-subtle text-[var(--text-muted)] cursor-not-allowed"
    } else {
    "bg-[var(--accent-color)] hover:bg-[var(--accent-hover)] text-white"
    }
    )
    }
    disabled=move || app_ctx.is_checking_update.get()
    on:click=on_check_update_now
    >
    {move || if app_ctx.is_checking_update.get() {
    view! {
    <span>"🔄 检测中..."</span>
    }.into_any()
    } else {
    view! {
    <span>"🔍 立即检查新版本"</span>
    }.into_any()
    }}
    </button>
    </div>

    // Update status message banner
    {move || {
    let msg = update_status_msg.get();
    if msg.is_empty() {
    view! { <div></div> }.into_any()
    } else if msg.starts_with('✓') {
    view! {
    <div class="p-2.5 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border-color)] text-xs text-[var(--success-color)] font-medium">
    {msg}
    </div>
    }.into_any()
    } else if msg.starts_with('✕') {
    view! {
    <div class="p-2.5 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border-color)] text-xs text-[var(--danger-color)] font-medium">
    {msg}
    </div>
    }.into_any()
    } else {
    view! {
    <div class="p-2.5 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border-color)] text-xs text-[var(--accent-color)] font-medium">
    {msg}
    </div>
    }.into_any()
    }
    }}

    // If an update is detected, show shortcut banner
    {move || {
    if let Some(info) = app_ctx.available_update.get() {
    let info_clone = info.clone();
    view! {
    <div class="p-3 bg-[var(--accent-soft)] border border-[var(--border-color)] rounded-xl flex flex-wrap items-center justify-between gap-3">
    <div>
    <div class="font-bold text-xs text-[var(--accent-color)]">
    {format!("🎉 现已发布新版本：v{} ({})", info_clone.latest_version, info_clone.release_name)}
    </div>
    <div class="text-[11px] text-[var(--accent-color)]">
    "点击右侧按钮查看详细更新日志并前往下载安装。"
    </div>
    </div>
    <button
    class="px-3 py-1 rounded bg-[var(--accent-color)] hover:bg-[var(--accent-hover)] text-white font-medium text-xs transition-colors shrink-0 cursor-pointer"
    on:click=move |_| app_ctx.is_update_modal_open.set(true)
    >
    "查看更新详情"
    </button>
    </div>
    }.into_any()
    } else {
    view! { <div></div> }.into_any()
    }
    }}
    </div>

    // Update Preferences Form
    <div class="p-4 rounded-xl border border-[var(--border-color)] space-y-3.5 surface-subtle">
    <h5 class="font-bold text-xs text-[var(--text-primary)]">"更新选项与远程源配置"</h5>

    <div class="flex flex-wrap items-center justify-between">
    <div>
    <label class="font-medium text-xs text-[var(--text-secondary)] block">"应用启动时自动检测新版本"</label>
    <span class="text-[11px] text-[var(--text-muted)]">"工作台启动后将在后台静默检测，发现更新时以徽标与弹窗提醒"</span>
    </div>
    <input
    type="checkbox"
    class="w-4 h-4 text-[var(--accent-color)] rounded cursor-pointer"
    prop:checked=move || auto_check_update.get()
    on:change=move |ev| auto_check_update.set(event_target_checked(&ev))
    />
    </div>

    <div class="space-y-1">
    <label class="font-medium text-xs text-[var(--text-secondary)] block">"自定义检测更新 API 源 (可选)"</label>
    <input
    type="text"
    class="w-full p-2 border border-[var(--border-color)] rounded surface-raised text-[var(--text-primary)] focus:outline-blue-500 font-mono text-xs"
    placeholder="默认使用官方 GitHub Releases API (留空即为默认)"
    prop:value=move || custom_update_url.get()
    on:input=move |ev| custom_update_url.set(event_target_value(&ev))
    />
    <p class="text-[10px] text-[var(--text-muted)]">"若在国内网络无法直接访问 GitHub，可配置镜像反代地址。"</p>
    </div>

    <button
    class="px-3.5 py-1.5 bg-[var(--accent-color)] hover:bg-[var(--accent-hover)] text-white rounded font-medium text-xs transition-colors cursor-pointer"
    on:click=on_save_update_settings
    >
    "保存更新检测偏好"
    </button>
    </div>

    // Links & Project Info
    <div class="pt-2 flex flex-wrap items-center justify-between gap-2 text-xs text-[var(--text-muted)] border-t border-[var(--border-color)]">
    <div class="flex items-center gap-3">
    <button
    class="hover:text-[var(--accent-color)] underline cursor-pointer"
    on:click=move |_| on_open_external("https://github.com/orderye/Easy-writing".to_string())
    >
    "GitHub 开源仓库"
    </button>
    <span>"·"</span>
    <button
    class="hover:text-[var(--accent-color)] underline cursor-pointer"
    on:click=move |_| on_open_external("https://github.com/orderye/Easy-writing/releases".to_string())
    >
    "历史版本 Releases"
    </button>
    <span>"·"</span>
    <button
    class="hover:text-[var(--accent-color)] underline cursor-pointer"
    on:click=move |_| on_open_external("https://github.com/orderye/Easy-writing/issues".to_string())
    >
    "问题反馈与建议"
    </button>
    </div>
    <span class="font-mono text-[10px] text-[var(--text-muted)]">"MIT License"</span>
    </div>
    </div>
    }.into_any(),

    _ => view! {
    // Default: LLM Profiles
    <div class="space-y-6">
    // Profile list
    <div class="space-y-2">
    <h4 class="font-bold text-xs text-[var(--text-secondary)]">"已配置的模型接口："</h4>
    // 钥匙串缺失提示：换设备后本机通常没有那些密钥，
    // 作者看到的应该是「缺少密钥」而不是网络错误。
    {move || {
    let missing: Vec<String> = app_ctx
    .missing_keys
    .get()
    .iter()
    .filter(|k| k.scope == "llm_profile")
    .map(|k| k.name.clone())
    .collect();
    if missing.is_empty() {
    return view! { <div></div> }.into_any();
    }
    view! {
    <div class="p-2.5 rounded-md border border-[var(--border-color)] bg-[var(--surface-subtle)] text-[var(--danger-color)]">
    <div class="font-bold">"缺少密钥"</div>
    <div>
    "以下配置在本机钥匙串里找不到 API Key（换设备后常见）："
    {missing.join("、")}
    </div>
    <div class="mt-1">
    "请删除对应配置后重新添加并填入密钥，否则 AI 调用会以「缺少密钥」被拦下。"
    </div>
    </div>
    }.into_any()
    }}
    <For
    each=move || profiles.get()
    key=|p| p.id.clone()
    children=move |p| {
    let p_id = p.id.clone();
    let p_id_for_test = p_id.clone();
    let p_id_for_del = p_id.clone();
    let p_for_edit = p.clone();
    let p_for_save = p.clone();

    // 该配置已保存的生成参数（PRD §5.1 P0）
    let saved_params = GenerationParams::parse_from_str(&p.params);
    let saved_temp_str = saved_params
    .temperature
    .map(|t| t.to_string())
    .unwrap_or_default();
    let saved_max_str = saved_params
    .max_tokens
    .map(|t| t.to_string())
    .unwrap_or_default();
    let saved_ctx_str = saved_params
    .context_window
    .map(|c| c.to_string())
    .unwrap_or_default();
    let saved_stream = saved_params.stream.unwrap_or(true);
    let is_editing = {
    let id = p_id.clone();
    move || editing_id.get().as_deref() == Some(id.as_str())
    };
    let is_editing_label = is_editing.clone();
    let is_editing_panel = is_editing.clone();

    view! {
    <div class="p-3 border border-[var(--border-color)] rounded-lg surface-subtle text-xs space-y-2">
    <div class="flex flex-wrap items-center justify-between">
    <div class="space-y-0.5">
    <div class="flex items-center gap-2">
    <span class="font-bold text-[var(--text-primary)]">{p.name.clone()}</span>
    <span class="text-[10px] bg-[var(--surface-subtle)] text-[var(--accent-color)] px-1.5 py-0.2 rounded font-mono">
    {p.protocol.clone()}
    </span>
    {if p.is_default {
    view! { <span class="text-[10px] bg-[var(--surface-subtle)] text-[var(--success-color)] px-1.5 py-0.2 rounded">"默认"</span> }.into_any()
    } else {
    view! { <span></span> }.into_any()
    }}
    </div>
    <div class="text-[var(--text-muted)] font-mono text-[11px]">
    "URL: " {p.base_url.clone()} " | Model: " {p.model.clone()}
    </div>
    <div class="text-[var(--text-muted)] text-[10px]">
    {gen_params_summary(&p.params)}
    </div>
    </div>
    <div class="flex items-center gap-2">
    <button
    class="px-2.5 py-1 surface-raised border border-[var(--border-color)] hover:surface-subtle text-[var(--text-secondary)] rounded text-xs transition-colors cursor-pointer"
    on:click=move |_| on_test_profile(p_id_for_test.clone())
    >
    "测试连接"
    </button>
    <button
    class="px-2.5 py-1 surface-raised border border-[var(--border-color)] hover:surface-subtle text-[var(--text-secondary)] rounded text-xs transition-colors cursor-pointer"
    on:click={
    let id = p_id.clone();
    let t = saved_temp_str.clone();
    let m = saved_max_str.clone();
    let c = saved_ctx_str.clone();
    move |_| {
    if editing_id.get().as_deref() == Some(id.as_str()) {
    editing_id.set(None);
    } else {
    edit_temperature.set(t.clone());
    edit_max_tokens.set(m.clone());
    edit_context_window.set(c.clone());
    edit_stream.set(saved_stream);
    editing_id.set(Some(id.clone()));
    }
    }
    }
    >
    {move || if is_editing_label() { "收起" } else { "生成参数" }}
    </button>
    <button
    class="px-2.5 py-1 text-[var(--danger-color)] hover:bg-[var(--surface-subtle)] rounded text-xs transition-colors cursor-pointer"
    on:click=move |_| on_delete_profile(p_id_for_del.clone())
    >
    "删除"
    </button>
    </div>
    </div>

    // 生成参数编辑区（PRD §5.1 P0）
    {move || if is_editing_panel() {
    let p_save = p_for_save.clone();
    let _ = &p_for_edit;
    view! {
    <div class="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-3 pt-2 border-t border-[var(--border-color)] items-end">
    <div class="space-y-1">
    <label class="font-medium text-[var(--text-secondary)]">"temperature"</label>
    <input
    type="number"
    step="0.1"
    min="0"
    max="2"
    class="w-full p-1.5 border border-[var(--border-color)] rounded font-mono"
    placeholder="留空用默认"
    prop:value=move || edit_temperature.get()
    on:input=move |ev| edit_temperature.set(event_target_value(&ev))
    />
    </div>
    <div class="space-y-1">
    <label class="font-medium text-[var(--text-secondary)]">"最大输出长度"</label>
    <input
    type="number"
    min="1"
    class="w-full p-1.5 border border-[var(--border-color)] rounded font-mono"
    placeholder="留空用默认"
    prop:value=move || edit_max_tokens.get()
    on:input=move |ev| edit_max_tokens.set(event_target_value(&ev))
    />
    </div>
    <div class="space-y-1">
    <label class="font-medium text-[var(--text-secondary)]">"上下文窗口 (token)"</label>
    <input
    type="number"
    min="1"
    class="w-full p-1.5 border border-[var(--border-color)] rounded font-mono"
    placeholder="留空用默认"
    prop:value=move || edit_context_window.get()
    on:input=move |ev| edit_context_window.set(event_target_value(&ev))
    />
    </div>
    <div class="flex items-center gap-2 pb-1.5">
    <input
    type="checkbox"
    class="w-3.5 h-3.5 text-[var(--accent-color)] rounded cursor-pointer"
    prop:checked=move || edit_stream.get()
    on:change=move |ev| edit_stream.set(event_target_checked(&ev))
    />
    <label class="font-medium text-[var(--text-secondary)]">"启用流式输出"</label>
    <button
    class="ml-auto px-3 py-1.5 bg-[var(--accent-color)] hover:bg-[var(--accent-hover)] text-white rounded font-medium transition-colors cursor-pointer"
    on:click=move |_| on_save_profile_params(p_save.clone())
    >
    "保存参数"
    </button>
    </div>
    </div>
    }.into_any()
    } else {
    view! { <div></div> }.into_any()
    }}
    </div>
    }
    }
    />
    </div>

    {move || {
    let msg = test_status.get();
    if msg.is_empty() {
    view! { <div></div> }.into_any()
    } else if msg.starts_with('✓') {
    view! {
    <div class="p-2.5 bg-[var(--surface-subtle)] border border-[var(--border-color)] rounded-md text-xs font-semibold text-[var(--success-color)]" role="status" aria-live="polite">
    {msg}
    </div>
    }.into_any()
    } else if msg.starts_with('✕') {
    view! {
    <div class="p-2.5 bg-[var(--surface-subtle)] border border-[var(--border-color)] rounded-md text-xs font-semibold text-[var(--danger-color)]" role="alert">
    {msg}
    </div>
    }.into_any()
    } else {
    view! {
    <div class="p-2.5 bg-[var(--surface-subtle)] border border-[var(--border-color)] rounded-md text-xs font-semibold text-[var(--accent-color)]">
    {msg}
    </div>
    }.into_any()
    }
    }}

    // Add new profile form
    <div class="border-t border-[var(--border-color)] pt-4 space-y-3">
    <h4 class="font-bold text-xs text-[var(--text-primary)]">"+ 添加新模型接口配置"</h4>
    <div class="grid grid-cols-1 sm:grid-cols-2 gap-3 text-xs">
    <div class="space-y-1">
    <label class="font-medium text-[var(--text-secondary)]">"配置名称"</label>
    <input
    type="text"
    class="w-full p-2 border border-[var(--border-color)] rounded focus:outline-blue-500"
    placeholder="如：DeepSeek / Claude 3.5 / 本地 Ollama"
    prop:value=move || form_name.get()
    on:input=move |ev| form_name.set(event_target_value(&ev))
    />
    </div>
    <div class="space-y-1">
    <label class="font-medium text-[var(--text-secondary)]">"协议规范"</label>
    <select
    class="w-full p-2 border border-[var(--border-color)] rounded focus:outline-blue-500 surface-raised"
    on:change=move |ev| form_protocol.set(event_target_value(&ev))
    >
    <option value="openai">"OpenAI 兼容协议"</option>
    <option value="anthropic">"Anthropic 兼容协议"</option>
    </select>
    </div>
    <div class="space-y-1">
    <label class="font-medium text-[var(--text-secondary)]">"Base URL 接口地址"</label>
    <input
    type="text"
    class="w-full p-2 border border-[var(--border-color)] rounded focus:outline-blue-500 font-mono"
    placeholder="https://api.openai.com/v1"
    prop:value=move || form_base_url.get()
    on:input=move |ev| form_base_url.set(event_target_value(&ev))
    />
    </div>
    <div class="space-y-1">
    <label class="font-medium text-[var(--text-secondary)]">"模型名称 (Model)"</label>
    <div class="flex items-center gap-2">
    <input
    type="text"
    class="flex-1 p-2 border border-[var(--border-color)] rounded focus:outline-blue-500 font-mono"
    placeholder="gpt-4o / deepseek-chat / claude-3-5-sonnet"
    prop:value=move || form_model.get()
    on:input=move |ev| form_model.set(event_target_value(&ev))
    />
    <button
    class="px-3 py-2 surface-raised border border-[var(--border-color)] hover:surface-subtle text-[var(--text-secondary)] rounded font-medium whitespace-nowrap transition-colors cursor-pointer disabled:opacity-50"
    title="按上方协议与 Base URL 拉取该接口的可用模型"
    disabled=move || is_fetching_models.get()
    on:click=on_fetch_models
    >
    {move || if is_fetching_models.get() { "拉取中..." } else { "拉取模型列表" }}
    </button>
    </div>
    </div>
    <div class="space-y-1">
    <label class="font-medium text-[var(--text-secondary)]">"temperature"</label>
    <input
    type="number"
    step="0.1"
    min="0"
    max="2"
    class="w-full p-2 border border-[var(--border-color)] rounded focus:outline-blue-500 font-mono"
    placeholder="留空使用接口默认值"
    prop:value=move || form_temperature.get()
    on:input=move |ev| form_temperature.set(event_target_value(&ev))
    />
    </div>
    <div class="space-y-1">
    <label class="font-medium text-[var(--text-secondary)]">"最大输出长度 (max_tokens)"</label>
    <input
    type="number"
    min="1"
    class="w-full p-2 border border-[var(--border-color)] rounded focus:outline-blue-500 font-mono"
    placeholder="留空使用接口默认值"
    prop:value=move || form_max_tokens.get()
    on:input=move |ev| form_max_tokens.set(event_target_value(&ev))
    />
    </div>
    <div class="space-y-1">
    <label class="font-medium text-[var(--text-secondary)]">"上下文窗口 (context_window, token)"</label>
    <input
    type="number"
    min="1"
    class="w-full p-2 border border-[var(--border-color)] rounded focus:outline-blue-500 font-mono"
    placeholder="留空使用接口默认值（决定带入 prompt 的设定预算）"
    prop:value=move || form_context_window.get()
    on:input=move |ev| form_context_window.set(event_target_value(&ev))
    />
    </div>
    <div class="sm:col-span-2 space-y-1">
    <label class="font-medium text-[var(--text-secondary)]">"API Key 密钥（保存至系统钥匙串，界面掩码，不随整库上传）"</label>
    <input
    type="password"
    class="w-full p-2 border border-[var(--border-color)] rounded focus:outline-blue-500 font-mono"
    placeholder="请输入以 sk- 开头的 API Key"
    prop:value=move || form_api_key.get()
    on:input=move |ev| form_api_key.set(event_target_value(&ev))
    />
    </div>
    <div class="sm:col-span-2 flex flex-wrap items-center gap-2">
    <input
    type="checkbox"
    class="w-3.5 h-3.5 text-[var(--accent-color)] rounded cursor-pointer"
    prop:checked=move || form_stream.get()
    on:change=move |ev| form_stream.set(event_target_checked(&ev))
    />
    <label class="font-medium text-[var(--text-secondary)]">"启用流式输出（关闭后一次性返回完整结果）"</label>
    </div>
    </div>

    // 拉取到的模型候选（PRD §5.1 P0）
    {move || {
    let models = remote_models.get();
    if models.is_empty() {
    view! { <div></div> }.into_any()
    } else {
    view! {
    <div class="border border-[var(--border-color)] rounded-lg surface-raised max-h-44 overflow-y-auto">
    <div class="px-3 py-1.5 surface-subtle text-[10px] text-[var(--text-muted)] font-semibold sticky top-0">
    {format!("可选模型（{} 个，点击即填入模型名称）", models.len())}
    </div>
    <For
    each=move || remote_models.get()
    key=|m| m.id.clone()
    children=move |m| {
    let model_id = m.id.clone();
    let owned = m.owned_by.clone();
    view! {
    <button
    class="w-full text-left px-3 py-1.5 hover:bg-[var(--surface-subtle)] border-b border-[var(--border-color)] last:border-b-0 flex flex-wrap items-center justify-between gap-2 cursor-pointer"
    on:click=move |_| form_model.set(model_id.clone())
    >
    <span class="font-mono text-[var(--text-secondary)] truncate">{m.id.clone()}</span>
    <span class="text-[10px] text-[var(--text-muted)] shrink-0">{owned.clone()}</span>
    </button>
    }
    }
    />
    </div>
    }.into_any()
    }
    }}

    <button
    class="px-4 py-2 bg-[var(--accent-color)] hover:bg-[var(--accent-hover)] text-white rounded font-medium text-xs shadow-xs transition-colors cursor-pointer"
    on:click=on_add_profile
    >
    "保存此接口配置"
    </button>
    </div>
    </div>
    }.into_any(),
    }}
    </div>
    </div>
    </ModalShell>
    }.into_any()
    } else {
    view! { <div></div> }.into_any()
    }
    }}
    }
}
