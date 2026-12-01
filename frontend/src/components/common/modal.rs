use leptos::ev;
use leptos::prelude::*;

/// 所有弹层的公共外壳。
///
/// 统一负责：遮罩层、`role="dialog"` / `aria-modal`、Esc 关闭、点击遮罩关闭
/// （可关）以及「点卡片不关闭」。调用方仍用 `if is_open` 控制挂载，
/// 因此这里只在打开时存在。
#[component]
pub fn ModalShell(
    on_close: Callback<()>,
    #[prop(default = "z-50 items-center justify-center p-6 bg-slate-900/50 backdrop-blur-xs")]
    overlay: &'static str,
    #[prop(optional)] close_on_backdrop: Option<Signal<bool>>,
    children: Children,
) -> impl IntoView {
    let close_on_backdrop = close_on_backdrop.unwrap_or_else(|| Signal::derive(|| true));

    // Esc 关闭；只在当前弹层挂载期间监听，卸载时移除。
    Effect::new(move |_| {
        let handle = window_event_listener(ev::keydown, move |ev: web_sys::KeyboardEvent| {
            if ev.key() == "Escape" {
                on_close.run(());
            }
        });
        on_cleanup(move || handle.remove());
    });

    let backdrop_close = move || {
        if close_on_backdrop.get_untracked() {
            on_close.run(());
        }
    };

    let class = format!("fixed inset-0 flex {overlay}");

    view! {
        <div
            class=class
            role="dialog"
            aria-modal="true"
            on:click=move |_| backdrop_close()
        >
            // display: contents：让卡片继续作为外层 flex 的直接子项，
            // 不改变既有布局；点击卡片时阻止冒泡到遮罩。
            <div class="contents" on:click=|ev| ev.stop_propagation()>
                {children()}
            </div>
        </div>
    }
}
