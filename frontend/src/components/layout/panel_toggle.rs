use crate::components::icons::{IconChevronLeft, IconChevronRight};
use leptos::prelude::*;

#[component]
pub fn LeftToggle(is_open: RwSignal<bool>) -> impl IntoView {
    view! {
        <button
            class="p-1.5 rounded-md hover:bg-[var(--surface-subtle)] text-[var(--text-secondary)] hover:text-[var(--text-primary)] focus:outline-none focus-visible:ring-2 focus-visible:ring-[var(--accent-color)] transition-colors flex items-center justify-center cursor-pointer"
            title=move || if is_open.get() { "折叠设定区" } else { "展开设定区" }
            type="button"
            aria-label=move || if is_open.get() { "折叠设定区" } else { "展开设定区" }
            aria-expanded=move || is_open.get()
            on:click=move |_| is_open.update(|v| *v = !*v)
        >
            <span class=move || if is_open.get() { "block" } else { "hidden" }>
                <IconChevronLeft class="w-3.5 h-3.5" />
            </span>
            <span class=move || if is_open.get() { "hidden" } else { "block" }>
                <IconChevronRight class="w-3.5 h-3.5" />
            </span>
        </button>
    }
}

#[component]
pub fn RightToggle(is_open: RwSignal<bool>) -> impl IntoView {
    view! {
        <button
            class="p-1.5 rounded-md hover:bg-[var(--surface-subtle)] text-[var(--text-secondary)] hover:text-[var(--text-primary)] focus:outline-none focus-visible:ring-2 focus-visible:ring-[var(--accent-color)] transition-colors flex items-center justify-center cursor-pointer"
            title=move || if is_open.get() { "折叠目录区" } else { "展开目录区" }
            type="button"
            aria-label=move || if is_open.get() { "折叠目录区" } else { "展开目录区" }
            aria-expanded=move || is_open.get()
            on:click=move |_| is_open.update(|v| *v = !*v)
        >
            <span class=move || if is_open.get() { "block" } else { "hidden" }>
                <IconChevronRight class="w-3.5 h-3.5" />
            </span>
            <span class=move || if is_open.get() { "hidden" } else { "block" }>
                <IconChevronLeft class="w-3.5 h-3.5" />
            </span>
        </button>
    }
}
