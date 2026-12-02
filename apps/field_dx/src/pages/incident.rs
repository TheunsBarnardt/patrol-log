use crate::state::{use_api, AuthState};
use dioxus::prelude::*;
use patrol_log_platform::{is_online, PlatformStore};
use patrol_log_shared::CreateIncidentRequest;
use patrol_log_ui_kit::{Button, Card, ErrorText, Field, PageHeader, TextArea, TextInput};

/// Manual Log Incident only — Agnes AI assist is planned later, not implemented.
#[component]
pub fn LogIncidentPage() -> Element {
    let auth = use_context::<Signal<AuthState>>();
    let mut category = use_signal(|| "general".to_string());
    let mut description = use_signal(|| String::new());
    let mut suburb_id = use_signal(|| String::new());
    let mut street = use_signal(|| String::new());
    let mut date = use_signal(|| String::new());
    let mut time = use_signal(|| String::new());
    let mut error = use_signal(|| Option::<String>::None);
    let mut ok = use_signal(|| Option::<String>::None);
    let mut busy = use_signal(|| false);

    rsx! {
        PageHeader {
            title: "Log incident".to_string(),
            subtitle: "Manual form only — Agnes AI assist deferred".to_string(),
        }
        Card {
            div { class: "pl-stack",
                Field { label: "Category".to_string(),
                    TextInput { value: category(), oninput: move |e: Event<FormData>| category.set(e.value()) }
                }
                Field { label: "Suburb id".to_string(),
                    TextInput { value: suburb_id(), oninput: move |e: Event<FormData>| suburb_id.set(e.value()) }
                }
                Field { label: "Street".to_string(),
                    TextInput { value: street(), oninput: move |e: Event<FormData>| street.set(e.value()) }
                }
                Field { label: "Date (YYYY-MM-DD)".to_string(),
                    TextInput { value: date(), oninput: move |e: Event<FormData>| date.set(e.value()) }
                }
                Field { label: "Time (HH:MM)".to_string(),
                    TextInput { value: time(), oninput: move |e: Event<FormData>| time.set(e.value()) }
                }
                Field { label: "Description".to_string(),
                    TextArea { value: description(), oninput: move |e: Event<FormData>| description.set(e.value()) }
                }
                ErrorText { message: error().unwrap_or_default() }
                if let Some(msg) = ok() { p { class: "pl-ok", "{msg}" } }
                Button {
                    disabled: busy(),
                    onclick: move |_| {
                        busy.set(true);
                        error.set(None);
                        let body = CreateIncidentRequest {
                            category: category(),
                            type_keys: vec!["general".to_string()],
                            phase: None,
                            date: date(),
                            time: time(),
                            suburb_id: suburb_id(),
                            street: if street().is_empty() { None } else { Some(street()) },
                            description: description(),
                            attendance: None,
                            received_from: None,
                        };
                        if !is_online() {
                            PlatformStore.push_outbox(patrol_log_platform::OutboxItem {
                                id: format!("inc-{}", chrono::Utc::now().timestamp_millis()),
                                kind: "create_incident".to_string(),
                                payload: serde_json::to_value(&body).unwrap_or_default(),
                                created_at: chrono::Utc::now().to_rfc3339(),
                            });
                            ok.set(Some("Saved to offline outbox".to_string()));
                            busy.set(false);
                            return;
                        }
                        let api = use_api(auth);
                        spawn(async move {
                            match api.create_incident(&body).await {
                                Ok(res) => ok.set(Some(format!("Created {}", res.ob_number))),
                                Err(err) => error.set(Some(err.to_string())),
                            }
                            busy.set(false);
                        });
                    },
                    "Submit incident"
                }
            }
        }
    }
}
