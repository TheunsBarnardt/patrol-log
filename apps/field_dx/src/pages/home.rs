use crate::state::{use_api, AuthState};
use crate::Route;
use dioxus::prelude::*;
use patrol_log_shared::StatsPeriod;
use patrol_log_ui_kit::{Button, Card, ErrorText, PageHeader, Spinner};

#[component]
pub fn HomePage() -> Element {
    let auth = use_context::<Signal<AuthState>>();
    let profile = auth().profile.clone();
    let mut error = use_signal(|| Option::<String>::None);
    let mut loading = use_signal(|| true);
    let mut active = use_signal(|| Option::<patrol_log_shared::ActivePatrolResponse>::None);
    let mut stats = use_signal(|| Option::<patrol_log_shared::PatrollerStats>::None);
    let navigator = use_navigator();

    use_effect(move || {
        let api = use_api(auth);
        spawn(async move {
            loading.set(true);
            match api.active_patrol().await {
                Ok(p) => active.set(p),
                Err(err) => error.set(Some(err.to_string())),
            }
            match api.my_patrol_stats(StatsPeriod::Month).await {
                Ok(s) => stats.set(Some(s)),
                Err(_) => {}
            }
            loading.set(false);
        });
    });

    rsx! {
        PageHeader {
            title: profile.as_ref().map(|p| format!("Hi, {}", p.call_sign)).unwrap_or_else(|| "Home".to_string()),
            subtitle: profile
                .as_ref()
                .map(|p| format!("{} · {}", p.name, p.sector))
                .unwrap_or_default(),
        }
        ErrorText { message: error().unwrap_or_default() }
        if loading() { Spinner {} }
        if let Some(s) = stats() {
            div { class: "pl-grid",
                div { class: "pl-kpi", div { class: "pl-muted", "KM" } div { class: "v", "{s.total_km:.1}" } }
                div { class: "pl-kpi", div { class: "pl-muted", "Hours" } div { class: "v", "{s.total_hours:.1}" } }
                div { class: "pl-kpi", div { class: "pl-muted", "Patrols" } div { class: "v", "{s.completed_patrols}" } }
            }
        }
        if let Some(p) = active() {
            Card { title: "Active patrol".to_string(),
                p { "{p.patrol_type.label()} · started {p.start_time}" }
                Button {
                    onclick: move |_| {
                        { let _ = navigator.push(Route::ActivePatrol { patrol_id: p.patrol_id.clone() }); }
                    },
                    "Open patrol"
                }
            }
        } else {
            Card { title: "No active patrol".to_string(),
                div { class: "pl-row",
                    Button { onclick: move |_| { { let _ = navigator.push(Route::Commence {}); } }, "Commence" }
                    Button { class: "pl-btn-secondary".to_string(), onclick: move |_| { { let _ = navigator.push(Route::Join {}); } }, "Join" }
                    Button { class: "pl-btn-ghost".to_string(), onclick: move |_| { { let _ = navigator.push(Route::Capture {}); } }, "Capture past" }
                }
            }
        }
    }
}
