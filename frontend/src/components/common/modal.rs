use leptos::ev;
use leptos::prelude::*;
use std::cell::RefCell;
use std::sync::atomic::{AtomicU64, Ordering};
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};

thread_local! {
    // 后打开的弹层在栈顶；Esc 只关闭栈顶，避免一次关掉多层。
    static MODAL_STACK: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
}

static NEXT_MODAL_ID: AtomicU64 = AtomicU64::new(1);

const FOCUSABLE_SELECTOR: &str = concat!(
    "a[href], area[href], button, input, select, textarea, iframe, object, embed, ",
    "[contenteditable=\"true\"], [tabindex]",
);

fn is_available(element: &Element) -> bool {
    if element.has_attribute("hidden") || element.has_attribute("inert") {
        return false;
    }
    if element.get_attribute("aria-hidden").as_deref() == Some("true") {
        return false;
    }
    let disabled = js_sys::Reflect::get(element, &"disabled".into())
        .ok()
        .and_then(|value| value.as_bool());
    if disabled == Some(true) {
        return false;
    }
    let rect = element.get_bounding_client_rect();
    rect.width() > 0.0 && rect.height() > 0.0
}

fn query_selector_all(element: &Element, selectors: &str) -> Option<js_sys::Object> {
    let mut prototype = js_sys::Reflect::get_prototype_of(element).ok()?;
    while !prototype.is_null() {
        let Ok(method) = js_sys::Reflect::get(&prototype, &"querySelectorAll".into()) else {
            return None;
        };
        if method.is_function() {
            let args = js_sys::Array::of1(&selectors.into());
            let function = method.dyn_ref::<js_sys::Function>()?;
            return js_sys::Reflect::apply(
                function,
                element,
                &args,
            )
            .ok()
            .and_then(|nodes| nodes.dyn_into::<js_sys::Object>().ok());
        }
        prototype = js_sys::Reflect::get_prototype_of(&prototype).ok()?;
    }
    None
}

fn focusable_elements(dialog: &Element) -> Vec<HtmlElement> {
    let Some(nodes) = query_selector_all(dialog, FOCUSABLE_SELECTOR) else {
        return Vec::new();
    };
    let nodes = js_sys::Array::from(&nodes);
    let mut elements = Vec::new();
    for node in nodes.iter() {
        let Some(element) = node.dyn_into::<Element>().ok() else {
            continue;
        };
        if !contains(dialog, &element) || !is_available(&element) {
            continue;
        }
        let Ok(element) = element.dyn_into::<HtmlElement>() else {
            continue;
        };
        if element.tab_index() >= 0 {
            elements.push(element);
        }
    }
    elements
}

fn is_top_modal(modal_id: u64) -> bool {
    MODAL_STACK.with(|stack| stack.borrow().last().copied() == Some(modal_id))
}

fn contains(dialog: &Element, element: &Element) -> bool {
    dialog.contains(Some(element))
}

/// 所有弹层的公共外壳。
///
/// 统一负责：遮罩层、`role="dialog"` / `aria-modal`、Esc 关闭、点击遮罩关闭
/// （可关）以及「点卡片不关闭」。调用方仍用 `if is_open` 控制挂载，
/// 因此这里只在打开时存在。
#[component]
pub fn ModalShell(
    on_close: Callback<()>,
    #[prop(default = "z-50 items-center justify-center p-6 bg-black/35 backdrop-blur-sm")]
    overlay: &'static str,
    #[prop(optional)] close_on_backdrop: Option<Signal<bool>>,
    #[prop(optional)] aria_label: Option<String>,
    #[prop(optional)] aria_labelledby: Option<String>,
    children: Children,
) -> impl IntoView {
    let close_on_backdrop = close_on_backdrop.unwrap_or_else(|| Signal::derive(|| true));
    let dialog_ref = NodeRef::<leptos::html::Div>::new();
    let modal_id = NEXT_MODAL_ID.fetch_add(1, Ordering::Relaxed);
    let previous_focus = document()
        .active_element()
        .and_then(|element| element.dyn_into::<HtmlElement>().ok());

    MODAL_STACK.with(|stack| stack.borrow_mut().push(modal_id));

    leptos::task::spawn_local(async move {
        if !is_top_modal(modal_id) {
            return;
        }
        let Some(dialog) = dialog_ref.get() else {
            return;
        };
        let autofocus = dialog
            .query_selector("[data-autofocus]")
            .ok()
            .flatten()
            .filter(|element| is_available(element))
            .and_then(|element| element.dyn_into::<HtmlElement>().ok());
        if let Some(element) = autofocus {
            let _ = element.focus();
        } else if let Some(element) = focusable_elements(&dialog).into_iter().next() {
            let _ = element.focus();
        } else {
            let _ = dialog.focus();
        }
    });

    let handle = window_event_listener(ev::keydown, move |ev: web_sys::KeyboardEvent| {
        if !is_top_modal(modal_id) {
            return;
        }
        if ev.key() == "Escape" {
            if close_on_backdrop.get_untracked() {
                ev.prevent_default();
                on_close.run(());
            }
            return;
        }
        if ev.key() != "Tab" {
            return;
        }
        let Some(dialog) = dialog_ref.get() else {
            return;
        };
        let elements = focusable_elements(&dialog);
        let Some(first) = elements.first() else {
            ev.prevent_default();
            let _ = dialog.focus();
            return;
        };
        let Some(last) = elements.last() else {
            return;
        };
        let active = document().active_element();
        let active = active.as_ref().and_then(|element| element.dyn_ref::<Element>());
        let dialog_element: &Element = dialog.as_ref();
        let wraps_forward = ev.shift_key()
            && active.is_none_or(|element| element == first.as_ref() || element == dialog_element);
        let wraps_backward = !ev.shift_key()
            && active.is_none_or(|element| element == last.as_ref() || element == dialog_element);
        let outside = active.is_none_or(|element| !contains(&dialog, element));
        if wraps_forward || wraps_backward || outside {
            ev.prevent_default();
            let target = if ev.shift_key() { last } else { first };
            let _ = target.focus();
        }
    });

    on_cleanup(move || {
        handle.remove();
        let was_top = MODAL_STACK.with(|stack| {
            let mut stack = stack.borrow_mut();
            let was_top = stack.last().copied() == Some(modal_id);
            stack.retain(|id| *id != modal_id);
            was_top
        });
        if was_top {
            if let Some(element) = previous_focus.filter(|element| element.is_connected()) {
                let _ = element.focus();
            }
        }
    });

    let backdrop_close = move || {
        if is_top_modal(modal_id) && close_on_backdrop.get_untracked() {
            on_close.run(());
        }
    };

    let class = format!("fixed inset-0 flex {overlay}");

    view! {
        <div
            node_ref=dialog_ref
            class=class
            role="dialog"
            aria-modal="true"
            aria_label=move || aria_label.clone()
            attr:aria-labelledby=move || aria_labelledby.clone()
            tabindex="-1"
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
