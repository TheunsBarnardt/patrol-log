use crate::state::{use_api, AuthState};
use crate::Route;
use dioxus::prelude::*;
use patrol_log_shared::{CapturePatrolRequest, PatrolType};
use patrol_log_ui_kit::{Button, Card, ErrorText, Field, PageHeader, TextInput};

#[component]
pub fn CapturePage() -> Element {
    let auth = use_context::<Signal<AuthState>>();
    let mut patrol_type = use_signal(|| PatrolType::Foot);
    let mut start_time = use_signal(|| String::new());
    let mut end_time = use_signal(|| String::new());
    let mut distance = use_signal(|| String::new());
    let mut vehicle = use_signal(|| String::new());
    let mut error = use_signal(|| Option::<String>::None);
    let mut ok = use_signal(|| Option::<String>::None);
    let mut busy = use_signal(|| false);
    let navigator = use_navigator();

    rsx! {
        PageHeader { title: "Capture past patrol".to_string(), subtitle: "Log after the fact".to_string() }
        Card {
            div { class: "pl-stack",
                Field { label: "Type".to_string(),
                    select {
                        class: "pl-select",
                        onchange: move |e| {
                            match e.value().as_str() {
                                "vehicle" => patrol_type.set(PatrolType::Vehicle),
                                "static" => patrol_type.set(PatrolType::Static),
                                "sector_monitoring" => patrol_type.set(PatrolType::SectorMonitoring),
                                "ops" => patrol_type.set(PatrolType::Ops),
                                "responding" => patrol_type.set(PatrolType::Responding),
                                _ => patrol_type.set(PatrolType::Foot),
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
                Field { label: "Start (ISO)".to_string(),
                    TextInput { value: start_time(), placeholder: "2026-01-01T18:00:00.000Z".to_string(), oninput: move |e: Event<FormData>| start_time.set(e.value()) }
                }
                Field { label: "End (ISO)".to_string(),
                    TextInput { value: end_time(), oninput: move |e: Event<FormData>| end_time.set(e.value()) }
                }
                Field { label: "Distance km".to_string(),
                    TextInput { value: distance(), oninput: move |e: Event<FormData>| distance.set(e.value()) }
                }
                Field { label: "Vehicle id (if required)".to_string(),
                    TextInput { value: vehicle(), oninput: move |e: Event<FormData>| vehicle.set(e.value()) }
                }
                ErrorText { message: error().unwrap_or_default() }
                if let Some(msg) = ok() { p { class: "pl-ok", "{msg}" } }
                Button {
                    disabled: busy(),
                    onclick: move |_| {
                        busy.set(true);
                        let api = use_api(auth);
                        let body = CapturePatrolRequest {
                            patrol_type: patrol_type(),
                            start_time: start_time(),
                            end_time: end_time(),
                            distance_km: distance().parse().ok(),
                            patrol_vehicle: if vehicle().is_empty() { None } else { Some(vehicle()) },
                            reason: None,
                            guest_names: None,
                        };
                        spawn(async move {
                            match api.capture_patrol(&body).await {
                                Ok(res) => {
                                    ok.set(Some(format!("Captured {}", res.patrol_id)));
                                    error.set(None);
                                    { let _ = navigator.push(Route::Home {}); }
                                }
                                Err(err) => error.set(Some(err.to_string())),
                            }
                            busy.set(false);
                        });
                    },
                    "Save capture"
                }
            }
        }
    }
}
