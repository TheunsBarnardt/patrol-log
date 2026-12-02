//! Pure Rust/UI (Dioxus) components — shadcn-inspired, no React.

use dioxus::prelude::*;
use dioxus::html::{FormData, MouseData};
use patrol_log_shared::APP_VERSION;

pub mod theme {
    pub const CSS: &str = r#"
:root {
  --pl-bg: #0f1419;
  --pl-surface: #1a222c;
  --pl-surface-2: #243040;
  --pl-border: #334155;
  --pl-text: #f1f5f9;
  --pl-muted: #94a3b8;
  --pl-accent: #38bdf8;
  --pl-accent-fg: #0f172a;
  --pl-danger: #f87171;
  --pl-ok: #4ade80;
  --pl-radius: 0.5rem;
  --pl-font: "Segoe UI", "Helvetica Neue", sans-serif;
}
html, body, #main { margin: 0; min-height: 100%; background: var(--pl-bg); color: var(--pl-text); font-family: var(--pl-font); }
* { box-sizing: border-box; }
a { color: var(--pl-accent); text-decoration: none; }
.pl-shell { min-height: 100vh; display: flex; flex-direction: column; }
.pl-header { display: flex; align-items: center; justify-content: space-between; gap: 1rem; padding: 0.75rem 1rem; background: var(--pl-surface); border-bottom: 1px solid var(--pl-border); position: sticky; top: 0; z-index: 20; }
.pl-brand { font-weight: 700; letter-spacing: 0.02em; }
.pl-nav { display: flex; flex-wrap: wrap; gap: 0.5rem; }
.pl-nav a, .pl-nav button.pl-link { background: transparent; border: 0; color: var(--pl-muted); padding: 0.35rem 0.6rem; border-radius: var(--pl-radius); cursor: pointer; font: inherit; }
.pl-nav a.active, .pl-nav a:hover, .pl-nav button.pl-link:hover { color: var(--pl-text); background: var(--pl-surface-2); }
.pl-main { flex: 1; padding: 1rem; max-width: 1100px; width: 100%; margin: 0 auto; }
.pl-card { background: var(--pl-surface); border: 1px solid var(--pl-border); border-radius: var(--pl-radius); padding: 1rem; margin-bottom: 1rem; }
.pl-card h2, .pl-card h3 { margin-top: 0; }
.pl-row { display: flex; flex-wrap: wrap; gap: 0.75rem; align-items: center; }
.pl-stack { display: flex; flex-direction: column; gap: 0.75rem; }
.pl-muted { color: var(--pl-muted); font-size: 0.9rem; }
.pl-error { color: var(--pl-danger); }
.pl-ok { color: var(--pl-ok); }
.pl-label { display: block; font-size: 0.85rem; color: var(--pl-muted); margin-bottom: 0.25rem; }
.pl-input, .pl-select, .pl-textarea {
  width: 100%; padding: 0.6rem 0.75rem; border-radius: var(--pl-radius);
  border: 1px solid var(--pl-border); background: var(--pl-surface-2); color: var(--pl-text); font: inherit;
}
.pl-textarea { min-height: 6rem; resize: vertical; }
.pl-btn {
  display: inline-flex; align-items: center; justify-content: center; gap: 0.4rem;
  padding: 0.55rem 1rem; border-radius: var(--pl-radius); border: 1px solid transparent;
  background: var(--pl-accent); color: var(--pl-accent-fg); font: inherit; font-weight: 600; cursor: pointer;
}
.pl-btn:disabled { opacity: 0.5; cursor: not-allowed; }
.pl-btn-secondary { background: var(--pl-surface-2); color: var(--pl-text); border-color: var(--pl-border); }
.pl-btn-danger { background: var(--pl-danger); color: #111; }
.pl-btn-ghost { background: transparent; color: var(--pl-muted); border-color: var(--pl-border); }
.pl-table { width: 100%; border-collapse: collapse; font-size: 0.9rem; }
.pl-table th, .pl-table td { text-align: left; padding: 0.55rem 0.4rem; border-bottom: 1px solid var(--pl-border); vertical-align: top; }
.pl-table th { color: var(--pl-muted); font-weight: 600; }
.pl-badge { display: inline-block; padding: 0.15rem 0.45rem; border-radius: 999px; background: var(--pl-surface-2); font-size: 0.75rem; }
.pl-grid { display: grid; gap: 0.75rem; grid-template-columns: repeat(auto-fit, minmax(140px, 1fr)); }
.pl-kpi { background: var(--pl-surface-2); border-radius: var(--pl-radius); padding: 0.75rem; }
.pl-kpi .v { font-size: 1.4rem; font-weight: 700; }
.pl-login { max-width: 380px; margin: 4rem auto; }
.pl-footer { padding: 1rem; text-align: center; color: var(--pl-muted); font-size: 0.8rem; }
@media (max-width: 720px) {
  .pl-header { flex-direction: column; align-items: stretch; }
  .pl-main { padding: 0.75rem; }
}
"#;
}

#[component]
pub fn AppStyles() -> Element {
    rsx! { style { {theme::CSS} } }
}

#[component]
pub fn VersionFooter(app_name: String) -> Element {
    rsx! {
        footer { class: "pl-footer",
            "{app_name} · v{APP_VERSION} · Rust/UI"
        }
    }
}

#[component]
pub fn Button(
    #[props(default)]
    class: String,
    #[props(default)]
    disabled: bool,
    #[props(default = "button".to_string())]
    r#type: String,
    #[props(default)]
    #[props(default)]
    onclick: EventHandler<Event<MouseData>>,
    children: Element,
) -> Element {
    let class = if class.is_empty() {
        "pl-btn".into()
    } else {
        format!("pl-btn {class}")
    };
    rsx! {
        button {
            class: "{class}",
            disabled: disabled,
            r#type: "{r#type}",
            onclick: move |e| onclick.call(e),
            {children}
        }
    }
}

#[component]
pub fn Field(
    label: String,
    children: Element,
) -> Element {
    rsx! {
        div {
            label { class: "pl-label", "{label}" }
            {children}
        }
    }
}

#[component]
pub fn TextInput(
    #[props(default)]
    value: String,
    #[props(default = "text".to_string())]
    r#type: String,
    #[props(default)]
    placeholder: String,
    oninput: EventHandler<Event<FormData>>,
) -> Element {
    rsx! {
        input {
            class: "pl-input",
            r#type: "{r#type}",
            value: "{value}",
            placeholder: "{placeholder}",
            oninput: move |e| oninput.call(e),
        }
    }
}

#[component]
pub fn TextArea(
    #[props(default)]
    value: String,
    #[props(default)]
    placeholder: String,
    oninput: EventHandler<Event<FormData>>,
) -> Element {
    rsx! {
        textarea {
            class: "pl-textarea",
            value: "{value}",
            placeholder: "{placeholder}",
            oninput: move |e| oninput.call(e),
        }
    }
}

#[component]
pub fn Card(#[props(default)] title: String, children: Element) -> Element {
    rsx! {
        section { class: "pl-card",
            if !title.is_empty() {
                h2 { "{title}" }
            }
            {children}
        }
    }
}

#[component]
pub fn PageHeader(title: String, #[props(default)] subtitle: String) -> Element {
    rsx! {
        div { class: "pl-stack", style: "margin-bottom: 1rem;",
            h1 { style: "margin: 0; font-size: 1.5rem;", "{title}" }
            if !subtitle.is_empty() {
                p { class: "pl-muted", style: "margin: 0;", "{subtitle}" }
            }
        }
    }
}

#[component]
pub fn ErrorText(message: String) -> Element {
    if message.is_empty() {
        return rsx! { span { style: "display:none;", "" } };
    }
    rsx! { p { class: "pl-error", "{message}" } }
}

#[component]
pub fn Spinner(#[props(default = "Loading…".to_string())] label: String) -> Element {
    rsx! { p { class: "pl-muted", "{label}" } }
}
