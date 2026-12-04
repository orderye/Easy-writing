use crate::tauri_api::invoke_cmd;
use leptos::prelude::*;
use shared_types::PromptTemplate;

/// 「修饰提示词模板」标签页。
///
/// 从原 config_modal.rs 拆出：该标签页只依赖模板列表，与其他标签页无状态耦合。
/// 每个模板的编辑草稿与保存提示都是该行局部信号，留在循环内部即可。
#[component]
pub fn PromptTab(prompt_templates: RwSignal<Vec<PromptTemplate>>) -> impl IntoView {
    view! {
    <div class="space-y-4">
    <div class="flex flex-wrap items-center justify-between pb-2 border-b border-[var(--border-color)]">
    <div>
    <h4 class="text-xs font-bold text-[var(--text-primary)]">"6 处修饰模块独立 Prompt 模板"</h4>
    <p class="text-[11px] text-[var(--text-muted)]">"自定义世界观、角色卡、剧情伏笔、全篇梗概、卷简介及章摘要的 AI 润色修饰指令，支持一键恢复出厂预设。"</p>
    </div>
    </div>

    <div class="space-y-3">
    {move || {
    let tmpls = prompt_templates.get();
    tmpls.into_iter().map(|item| {
    let key = StoredValue::new(item.key);
    let name = item.name;
    let def_tmpl = StoredValue::new(item.default_template);
    let tmpl_signal = RwSignal::new(item.template);
    let save_msg = RwSignal::new(String::new());

    view! {
    <div class="border border-[var(--border-color)] rounded-lg p-3 surface-subtle space-y-2">
    <div class="flex flex-wrap items-start justify-between gap-2">
    <div class="flex items-center gap-2">
    <span class="font-bold text-xs text-[var(--text-primary)]">{name}</span>
    <span class="text-[10px] font-mono px-1.5 py-0.2 surface-subtle text-[var(--text-secondary)] rounded">
    {move || key.get_value()}
    </span>
    {move || if tmpl_signal.get() != def_tmpl.get_value() {
    view! {
    <span class="text-[10px] px-1.5 py-0.2 bg-[var(--surface-subtle)] text-[var(--warning-color)] rounded border border-[var(--border-color)]">
    "已自定义"
    </span>
    }.into_any()
    } else {
    view! {
    <span class="text-[10px] px-1.5 py-0.2 surface-subtle text-[var(--text-muted)] rounded">
    "默认预设"
    </span>
    }.into_any()
    }}
    </div>
    <div class="flex items-center gap-2">
    <span class="text-[11px] text-[var(--success-color)]">{move || save_msg.get()}</span>
    {move || if tmpl_signal.get() != def_tmpl.get_value() {
    view! {
    <button
    class="text-xs text-[var(--text-muted)] hover:text-[var(--text-secondary)] hover:surface-subtle px-2 py-1 rounded transition-colors cursor-pointer"
    on:click=move |_| {
    let k = key.get_value();
    let dt = def_tmpl.get_value();
    leptos::task::spawn_local(async move {
    if invoke_cmd("reset_prompt_template")
    .arg("key", k)
    .send_unit()
    .await
    .is_ok()
    {
    tmpl_signal.set(dt);
    save_msg.set("已恢复出厂默认预设 ✓".to_string());
    }
    });
    }
    >
    "恢复默认"
    </button>
    }.into_any()
    } else {
    view! { <div></div> }.into_any()
    }}
    <button
    class="text-xs bg-[var(--accent-color)] hover:bg-[var(--accent-hover)] text-white px-3 py-1 rounded font-medium shadow-xs transition-colors cursor-pointer"
    on:click=move |_| {
    let k = key.get_value();
    let t = tmpl_signal.get();
    leptos::task::spawn_local(async move {
    if invoke_cmd("save_prompt_template")
    .arg("key", k)
    .arg("template", t)
    .send_unit()
    .await
    .is_ok()
    {
    save_msg.set("已保存自定义模板 ✓".to_string());
    }
    });
    }
    >
    "保存修改"
    </button>
    </div>
    </div>
    <textarea
    aria-label="修饰提示词模板"
                                    class="w-full text-xs text-[var(--text-secondary)] surface-raised border border-[var(--border-color)] rounded-md p-2 min-h-[70px] leading-relaxed font-mono focus:outline-hidden focus:ring-1 ring-[var(--accent-color)]"
    prop:value=move || tmpl_signal.get()
    on:input=move |ev| tmpl_signal.set(event_target_value(&ev))
    ></textarea>
    </div>
    }
    }).collect::<Vec<_>>()
    }}
    </div>
    </div>
    }
}
