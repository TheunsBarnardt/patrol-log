use crate::state::{use_api, AuthState};
use dioxus::prelude::*;
use patrol_log_shared::StatsPeriod;
use patrol_log_ui_kit::{Card, ErrorText, PageHeader, Spinner};

#[component]
pub fn DashboardPage() -> Element {
    let auth = use_context::<Signal<AuthState>>();
    let mut error = use_signal(|| Option::<String>::None);
    let mut loading = use_signal(|| true);
    let mut overview = use_signal(|| Option::<patrol_log_shared::DashboardOverview>::None);

    use_effect(move || {
        let api = use_api(auth);
        spawn(async move {
            loading.set(true);
            match api.dashboard_overview(StatsPeriod::Month).await {
                Ok(data) => {
                    overview.set(Some(data));
                    error.set(None);
                }
                Err(err) => error.set(Some(err.to_string())),
            }
            loading.set(false);
        });
    });

    rsx! {
        PageHeader {
            title: "Dashboard".to_string(),
            subtitle: "Ops overview (no live map in Rust cutover)".to_string(),
        }
        ErrorText { message: error().unwrap_or_default() }
        if loading() {
            Spinner {}
        } else if let Some(data) = overview() {
            div { class: "pl-grid",
                div { class: "pl-kpi", div { class: "pl-muted", "KM" } div { class: "v", "{data.kpis.total_km:.1}" } }
                div { class: "pl-kpi", div { class: "pl-muted", "Hours" } div { class: "v", "{data.kpis.total_hours:.1}" } }
                div { class: "pl-kpi", div { class: "pl-muted", "Completed" } div { class: "v", "{data.kpis.completed_patrols}" } }
                div { class: "pl-kpi", div { class: "pl-muted", "Active" } div { class: "v", "{data.kpis.active_patrols}" } }
                div { class: "pl-kpi", div { class: "pl-muted", "Members" } div { class: "v", "{data.kpis.unique_members}" } }
            }
            Card { title: "Members".to_string(),
                table { class: "pl-table",
                    thead {
                        tr {
                            th { "Call sign" }
                            th { "Name" }
                            th { "Patrols" }
                            th { "Hours" }
                            th { "KM" }
                        }
                    }
                    tbody {
                        for m in data.members.iter() {
                            tr {
                                key: "{m.patroller_id}",
                                td { "{m.call_sign}" }
                                td { "{m.name}" }
                                td { "{m.patrol_count}" }
                                td { "{m.hours:.1}" }
                                td { "{m.km:.1}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
