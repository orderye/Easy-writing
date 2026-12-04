use crate::components::common::modal::ModalShell;
use crate::state::AppContext;
use crate::tauri_api::invoke_cmd;
use leptos::prelude::*;

#[component]
pub fn UpdateModal(is_open: RwSignal<bool>, app_ctx: AppContext) -> impl IntoView {
    let update_info = move || app_ctx.available_update.get();

    let on_open_download = move |url: String| {
        leptos::task::spawn_local(async move {
            let _ = invoke_cmd("open_external_url")
                .arg("url", url)
                .send_unit()
                .await;
        });
    };

    let on_ignore_version = move |version: String| {
        is_open.set(false);
        app_ctx.has_update_badge.set(false);
        leptos::task::spawn_local(async move {
            let _ = invoke_cmd("set_ignored_update_version")
                .arg("version", version)
                .send_unit()
                .await;
        });
    };

    view! {
    {move || {
    if is_open.get() {
    if let Some(info) = update_info() {
    let info_clone = info.clone();
    let target_download_url = info.download_url.clone();
    let html_url = info.html_url.clone();
    let version_for_ignore = info.latest_version.clone();
    let assets = info.assets.clone();

    view! {
    <ModalShell on_close=Callback::new(move |_| is_open.set(false)) overlay="bg-black/40 backdrop-blur-xs items-center justify-center z-50 p-4 select-none">
    <div class="surface-modal rounded-2xl shadow-2xl max-w-xl w-full border border-[var(--border-color)] overflow-hidden flex flex-col max-h-[calc(100dvh-2rem)] animate-in fade-in zoom-in-95">
    // Header Banner
    <div class="shrink-0 px-4 sm:px-6 py-5 surface-subtle border-b border-[var(--border-color)] text-[var(--text-primary)] flex flex-wrap items-center justify-between gap-3">
    <div class="flex items-center gap-3">
    <div class="w-10 h-10 rounded-xl bg-[var(--accent-color)] text-white flex items-center justify-center text-xl shrink-0">
    "✨"
    </div>
    <div>
    <h3 class="font-bold text-base tracking-tight leading-snug">"发现 Easy-writing 新版本"</h3>
    <p class="text-xs text-[var(--text-muted)] font-medium">
    {format!("当前版本 v{} · 最新发布 v{}", info.current_version, info.latest_version)}
    </p>
    </div>
    </div>
    <button
    class="text-[var(--text-muted)] hover:text-[var(--text-primary)] hover:surface-raised rounded-lg p-1.5 transition-colors cursor-pointer text-base"
    title="关闭" aria-label="关闭更新详情"
    on:click=move |_| is_open.set(false)
    >
    "✕"
    </button>
    </div>

    // Content Body
    <div class="min-h-0 p-4 sm:p-6 space-y-4 overflow-y-auto overscroll-contain flex-1 text-[var(--text-secondary)] text-xs">
    // Release Title & Date Badge
    <div class="flex flex-wrap items-start justify-between gap-2 border-b border-[var(--border-color)] pb-3">
    <div class="font-bold text-sm text-[var(--text-primary)] min-w-0 break-words">
    {info_clone.release_name}
    </div>
    <span class="text-[11px] font-mono bg-[var(--surface-subtle)] text-[var(--accent-color)] px-2.5 py-0.5 rounded-full border border-[var(--border-color)]">
    {if !info_clone.published_at.is_empty() {
    info_clone.published_at.chars().take(10).collect::<String>()
    } else {
    "最新发布".to_string()
    }}
    </span>
    </div>

    // Release Notes
    <div class="space-y-1.5">
    <label class="font-semibold text-[var(--text-secondary)] text-[11px] uppercase tracking-wider block">
    "版本更新日志"
    </label>
    <div class="surface-subtle rounded-xl p-3.5 border border-[var(--border-color)] max-h-56 overflow-y-auto font-sans leading-relaxed text-[var(--text-secondary)] whitespace-pre-wrap select-text">
    {info_clone.release_notes}
    </div>
    </div>

    // Direct assets if available
    {if !assets.is_empty() {
    view! {
    <div class="space-y-1.5">
    <label class="font-semibold text-[var(--text-secondary)] text-[11px] uppercase tracking-wider block">
    "安装包文件下载"
    </label>
    <div class="grid grid-cols-1 gap-1.5">
    {assets.into_iter().map(|asset| {
    let asset_url = asset.browser_download_url.clone();
    let size_mb = format!("{:.1} MB", (asset.size as f64) / (1024.0 * 1024.0));
    let sha = asset.sha256.clone();
    view! {
    <div
    class="flex flex-wrap items-center justify-between p-2 rounded-lg surface-subtle hover:bg-[var(--surface-subtle)] border border-[var(--border-color)] cursor-pointer transition-colors group"
    on:click=move |_| on_open_download(asset_url.clone())
    >
    <div class="flex items-center gap-2 truncate">
    <span class="text-[var(--text-muted)] hover:text-[var(--accent-color)]">"📦"</span>
    <span class="font-mono text-[var(--text-primary)] font-medium truncate">{asset.name}</span>
    </div>
    <div class="flex items-center gap-2 shrink-0">
    <span class="text-[var(--text-muted)] font-mono text-[10px]">{size_mb}</span>
    <span class="text-[var(--accent-color)] font-semibold group-hover:underline">"下载 →"</span>
    </div>
    </div>
    // SHA-256 展示（任务书 T13）：来源是 Release 的 SHA256SUMS.txt，
    // 后端没匹配到就为空 —— 空值不展示，不编造。
    {if !sha.is_empty() {
    view! {
    <div class="px-2 pb-1.5 -mt-1 space-y-0.5">
    <div class="flex items-center gap-1.5 text-[10px] font-mono text-[var(--text-muted)] select-text">
    <span class="shrink-0 font-sans font-semibold text-[var(--text-muted)]">"SHA-256"</span>
    <span class="truncate" title={sha.clone()}>{sha.clone()}</span>
    </div>
    <div class="text-[10px] text-[var(--text-muted)] font-sans">
    "校验方法：下载后执行 shasum -a 256 <文件名>（macOS）或 certutil -hashfile <文件名> SHA256（Windows），与上行比对一致方可安装。"
    </div>
    </div>
    }.into_any()
    } else {
    view! { <div></div> }.into_any()
    }}
    }
    }).collect_view()}
    </div>
    </div>
    }.into_any()
    } else {
    view! { <div></div> }.into_any()
    }}
    </div>

    // Footer Actions
    <div class="shrink-0 flex-wrap px-4 sm:px-6 py-4 surface-subtle border-t border-[var(--border-color)] flex items-center justify-between gap-2">
    <button
    class="text-xs text-[var(--text-muted)] hover:text-[var(--text-secondary)] transition-colors cursor-pointer"
    title="不再提示此版本的更新"
    on:click=move |_| on_ignore_version(version_for_ignore.clone())
    >
    "跳过此版本"
    </button>

    <div class="flex flex-wrap items-center gap-2.5">
    <button
    class="px-3.5 py-1.5 rounded-lg border border-[var(--border-color)] hover:surface-subtle text-[var(--text-secondary)] font-medium text-xs transition-colors cursor-pointer"
    on:click=move |_| is_open.set(false)
    >
    "稍后提醒"
    </button>
    <button
    class="px-4 py-1.5 rounded-lg bg-[var(--accent-color)] hover:bg-[var(--accent-hover)] text-white font-medium text-xs shadow-sm hover:shadow transition-all flex items-center gap-1.5 cursor-pointer"
    on:click=move |_| on_open_download(if !target_download_url.is_empty() { target_download_url.clone() } else { html_url.clone() })
    >
    <span>"🚀 前往下载 / 发布页"</span>
    </button>
    </div>
    </div>
    </div>
    </ModalShell>
    }.into_any()
    } else {
    view! { <div></div> }.into_any()
    }
    } else {
    view! { <div></div> }.into_any()
    }
    }}
    }
}
