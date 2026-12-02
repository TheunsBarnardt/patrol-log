use crate::state::{use_api, AuthState};
use crate::Route;
use dioxus::prelude::*;
use patrol_log_shared::{CommencePatrolRequest, PatrolType};
use patrol_log_ui_kit::{Button, Card, ErrorText, Field, PageHeader, TextInput};

#[component]
pub fn CommencePage() -> Element {
    let auth = use_context::<Signal<AuthState>>();
    let mut patrol_type = use_signal(|| PatrolType::Foot);
    let mut vehicle = use_signal(|| String::new());
    let mut odometer = use_signal(|| String::new());
    let mut guests = use_signal(|| String::new());
    let mut error = use_signal(|| Option::<String>::None);
    let mut busy = use_signal(|| false);
    let navigator = use_navigator();

    rsx! {
        PageHeader { title: "Commence patrol".to_string(), subtitle: "No GPS in Rust cutover".to_string() }
        Card {
            div { class: "pl-stack",
                Field { label: "Patrol type".to_string(),
                    select {
                        class: "pl-select",
                        onchange: move |e| {
                            let v = e.value();
                            if let Some(t) = PatrolType::all().iter().find(|t| format!("{:?}", t).to_lowercase().contains(&v.to_lowercase()) || t.label().eq_ignore_ascii_case(&v)) {
                                patrol_type.set(*t);
                            }
                            match v.as_str() {
                                "foot" => patrol_type.set(PatrolType::Foot),
                                "vehicle" => patrol_type.set(PatrolType::Vehicle),
                                "static" => patrol_type.set(PatrolType::Static),
                                "sector_monitoring" => patrol_type.set(PatrolType::SectorMonitoring),
                                "ops" => patrol_type.set(PatrolType::Ops),
                                "responding" => patrol_type.set(PatrolType::Responding),
                                _ => {}
                            }
                        },
                        option { value: "foot", "Foot" }
                        option { value: "vehicle", "Vehicle" }
                        option { value: "static", "Static" }
                        option { value: "sector_monitoring", "Sector monitoring" }
                        option { value: "ops", "OPS" }
                        option { value: "responding", "Responding" }
                    }
                }
                if patrol_type().requires_vehicle() {
                    Field { label: "Vehicle id".to_string(),
                        TextInput { value: vehicle(), oninput: move |e: Event<FormData>| vehicle.set(e.value()) }
                    }
                    Field { label: "Odometer start (optional)".to_string(),
                        TextInput { value: odometer(), oninput: move |e: Event<FormData>| odometer.set(e.value()) }
                    }
                }
                Field { label: "Guest names (comma-separated)".to_string(),
                    TextInput { value: guests(), oninput: move |e: Event<FormData>| guests.set(e.value()) }
                }
                ErrorText { message: error().unwrap_or_default() }
                Button {
                    disabled: busy(),
                    onclick: move |_| {
                        if busy() { return; }
                        busy.set(true);
                        error.set(None);
                        let api = use_api(auth);
                        let guest_names: Vec<String> = guests()
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect();
                        let body = CommencePatrolRequest {
                            joined_patroller_call_signs: vec![],
                            guest_names: if guest_names.is_empty() { None } else { Some(guest_names) },
                            patrol_type: patrol_type(),
                            patrol_vehicle: if vehicle().is_empty() { None } else { Some(vehicle()) },
                            odometer_start: odometer().parse().ok(),
                        };
                        spawn(async move {
                            match api.commence_patrol(&body).await {
                                Ok(p) => {
                                    let _ = navigator.push(Route::ActivePatrol {
                                        patrol_id: p.patrol_id,
                                    });
                                }
                                Err(err) => error.set(Some(err.to_string())),
                            }
                            busy.set(false);
                        });
                    },
                    if busy() { "Starting…" } else { "Start patrol" }
                }
            }
        }
    }
}
