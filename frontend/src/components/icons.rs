use kubai_icons::line::{self, Variant};
use kubai_icons::Paint;
use leptos::prelude::*;

fn line_elements(icon: &line::Icon, width: f64, ids: &str) -> String {
    let mut paint = Paint::solid("currentColor");
    paint.ids = ids.to_string();
    icon.look(Variant::Outline, width).elements(&paint)
}

#[component]
pub fn IconSave(#[prop(default = "w-4 h-4")] class: &'static str) -> impl IntoView {
    let inner = line_elements(&line::save(), 2.0, "kb-save-");
    view! {
        <svg class=class viewBox="0 0 24 24" fill="none" inner_html=inner />
    }
}

#[component]
pub fn IconCheck(#[prop(default = "w-4 h-4")] class: &'static str) -> impl IntoView {
    let inner = line_elements(&line::check(), 2.0, "kb-check-");
    view! {
        <svg class=class viewBox="0 0 24 24" fill="none" inner_html=inner />
    }
}

#[component]
pub fn IconRefresh(#[prop(default = "w-4 h-4")] class: &'static str) -> impl IntoView {
    let inner = line_elements(&line::sync(), 2.0, "kb-sync-");
    view! {
        <svg class=class viewBox="0 0 24 24" fill="none" inner_html=inner />
    }
}

#[component]
pub fn IconSearch(#[prop(default = "w-4 h-4")] class: &'static str) -> impl IntoView {
    let inner = line_elements(&line::search(), 2.0, "kb-search-");
    view! {
        <svg class=class viewBox="0 0 24 24" fill="none" inner_html=inner />
    }
}

#[component]
pub fn IconSettings(#[prop(default = "w-4 h-4")] class: &'static str) -> impl IntoView {
    let inner = line_elements(&line::settings(), 2.0, "kb-settings-");
    view! {
        <svg class=class viewBox="0 0 24 24" fill="none" inner_html=inner />
    }
}

#[component]
pub fn IconHistory(#[prop(default = "w-4 h-4")] class: &'static str) -> impl IntoView {
    let inner = line_elements(&line::history(), 2.0, "kb-history-");
    view! {
        <svg class=class viewBox="0 0 24 24" fill="none" inner_html=inner />
    }
}

#[component]
pub fn IconSparkles(#[prop(default = "w-4 h-4")] class: &'static str) -> impl IntoView {
    let inner = line_elements(&line::sparkles(), 2.0, "kb-sparkles-");
    view! {
        <svg class=class viewBox="0 0 24 24" fill="none" inner_html=inner />
    }
}

#[component]
pub fn IconZap(#[prop(default = "w-4 h-4")] class: &'static str) -> impl IntoView {
    let inner = line_elements(&line::zap(), 2.0, "kb-zap-");
    view! {
        <svg class=class viewBox="0 0 24 24" fill="none" inner_html=inner />
    }
}

#[component]
pub fn IconBookOpen(#[prop(default = "w-4 h-4")] class: &'static str) -> impl IntoView {
    let inner = line_elements(&line::book_open(), 2.0, "kb-book-open-");
    view! {
        <svg class=class viewBox="0 0 24 24" fill="none" inner_html=inner />
    }
}

#[component]
pub fn IconFolder(#[prop(default = "w-4 h-4")] class: &'static str) -> impl IntoView {
    let inner = line_elements(&line::folder(), 2.0, "kb-folder-");
    view! {
        <svg class=class viewBox="0 0 24 24" fill="none" inner_html=inner />
    }
}

#[component]
pub fn IconImage(#[prop(default = "w-4 h-4")] class: &'static str) -> impl IntoView {
    let inner = line_elements(&line::image(), 2.0, "kb-image-");
    view! {
        <svg class=class viewBox="0 0 24 24" fill="none" inner_html=inner />
    }
}

#[component]
pub fn IconAlertTriangle(#[prop(default = "w-4 h-4")] class: &'static str) -> impl IntoView {
    let inner = line_elements(&line::triangle_alert(), 2.0, "kb-triangle-alert-");
    view! {
        <svg class=class viewBox="0 0 24 24" fill="none" inner_html=inner />
    }
}

#[component]
pub fn IconMaximize(#[prop(default = "w-4 h-4")] class: &'static str) -> impl IntoView {
    let inner = line_elements(&line::maximize(), 2.0, "kb-maximize-");
    view! {
        <svg class=class viewBox="0 0 24 24" fill="none" inner_html=inner />
    }
}

#[component]
pub fn IconChevronLeft(#[prop(default = "w-4 h-4")] class: &'static str) -> impl IntoView {
    let inner = line_elements(&line::chevron_left(), 2.0, "kb-chevron-left-");
    view! {
        <svg class=class viewBox="0 0 24 24" fill="none" inner_html=inner />
    }
}

#[component]
pub fn IconChevronRight(#[prop(default = "w-4 h-4")] class: &'static str) -> impl IntoView {
    let inner = line_elements(&line::chevron_right(), 2.0, "kb-chevron-right-");
    view! {
        <svg class=class viewBox="0 0 24 24" fill="none" inner_html=inner />
    }
}

#[component]
pub fn IconDownload(#[prop(default = "w-4 h-4")] class: &'static str) -> impl IntoView {
    let inner = line_elements(&line::download(), 2.0, "kb-download-");
    view! {
        <svg class=class viewBox="0 0 24 24" fill="none" inner_html=inner />
    }
}

#[component]
pub fn IconDroplet(#[prop(default = "w-4 h-4")] class: &'static str) -> impl IntoView {
    let inner = line_elements(&line::droplet(), 1.8, "kb-droplet-");
    view! {
        <svg class=class viewBox="0 0 24 24" fill="none" inner_html=inner />
    }
}

#[component]
pub fn IconPanelRight(#[prop(default = "w-4 h-4")] class: &'static str) -> impl IntoView {
    let inner = line_elements(&line::panel_right(), 1.8, "kb-panel-right-");
    view! {
        <svg class=class viewBox="0 0 24 24" fill="none" inner_html=inner />
    }
}

#[component]
pub fn IconUpload(#[prop(default = "w-4 h-4")] class: &'static str) -> impl IntoView {
    let inner = line_elements(&line::upload(), 1.8, "kb-upload-");
    view! {
        <svg class=class viewBox="0 0 24 24" fill="none" inner_html=inner />
    }
}

#[component]
pub fn IconChevronDown(#[prop(default = "w-3.5 h-3.5")] class: &'static str) -> impl IntoView {
    let inner = line_elements(&line::chevron_down(), 2.0, "kb-chevron-down-");
    view! {
        <svg class=class viewBox="0 0 24 24" fill="none" inner_html=inner />
    }
}

#[component]
pub fn IconFileText(#[prop(default = "w-4 h-4")] class: &'static str) -> impl IntoView {
    let inner = line_elements(&line::file_text(), 1.8, "kb-file-text-");
    view! {
        <svg class=class viewBox="0 0 24 24" fill="none" inner_html=inner />
    }
}

#[component]
pub fn IconSliders(#[prop(default = "w-4 h-4")] class: &'static str) -> impl IntoView {
    let inner = line_elements(&line::sliders(), 1.8, "kb-sliders-");
    view! {
        <svg class=class viewBox="0 0 24 24" fill="none" inner_html=inner />
    }
}

#[component]
pub fn IconPlus(#[prop(default = "w-4 h-4")] class: &'static str) -> impl IntoView {
    let inner = line_elements(&line::plus(), 2.0, "kb-plus-");
    view! {
        <svg class=class viewBox="0 0 24 24" fill="none" inner_html=inner />
    }
}

#[component]
pub fn IconSun(#[prop(default = "w-4 h-4")] class: &'static str) -> impl IntoView {
    let inner = line_elements(&line::sun(), 1.8, "kb-sun-");
    view! {
        <svg class=class viewBox="0 0 24 24" fill="none" inner_html=inner />
    }
}

#[component]
pub fn IconMoon(#[prop(default = "w-4 h-4")] class: &'static str) -> impl IntoView {
    let inner = line_elements(&line::moon(), 1.8, "kb-moon-");
    view! {
        <svg class=class viewBox="0 0 24 24" fill="none" inner_html=inner />
    }
}
