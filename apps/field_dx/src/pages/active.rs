use crate::state::{use_api, AuthState};
use crate::Route;
use dioxus::prelude::*;
use patrol_log_shared::StandDownRequest;
use patrol_log_ui_kit::{Button, Card, ErrorText, Field, PageHeader, Spinner, TextInput};

#[component]
pub fn ActivePatrolPage(patrol_id: String) -> Element {
    let auth = use_context::<Signal<AuthState>>();
    let mut error = use_signal(|| Option::<String>::None);
    let mut loading = use_signal(|| true);
    let mut patrol = use_signal(|| Option::<patrol_log_shared::ActivePatrolResponse>::None);
    let mut distance = use_signal(|| String::new());
    let mut odometer_end = use_signal(|| String::new());
    let mut busy = use_signal(|| false);
    let navigator = use_navigator();

    use_effect(move || {
        let api = use_api(auth);
        spawn(async move {
            loading.set(true);
            match api.active_patrol().await {
                Ok(p) => {
                    patrol.set(p);
                    error.set(None);
                }
                Err(err) => error.set(Some(err.to_string())),
            }
            loading.set(false);
        });
    });

    rsx! {
        PageHeader { title: "Active patrol".to_string(), subtitle: patrol_id.clone() }
        ErrorText { message: error().unwrap_or_default() }
        if loading() {
            Spinner {}
        } else if let Some(p) = patrol() {
            {
                let role = format!("{:?}", p.my_role).to_lowercase();
                let joined = p
                    .joined_patrollers
                    .iter()
                    .map(|j| j.call_sign.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                let guests = p
                    .guests
                    .iter()
                    .map(|g| g.display_name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                let type_label = p.patrol_type.label().to_string();
                let primary = p.primary_patroller_call_sign.clone();
                let start = p.start_time.clone();
                let pid = p.patrol_id.clone();
                rsx! {
                    Card {
                        p { strong { "{type_label}" } " · role {role}" }
                        p { class: "pl-muted", "Primary {primary} · started {start}" }
                        if !joined.is_empty() {
                            p { "Joined: {joined}" }
                        }
                        if !guests.is_empty() {
                            p { "Guests: {guests}" }
                        }
                    }
                    Card { title: "Stand down".to_string(),
                        div { class: "pl-stack",
                            Field { label: "Distance km (if needed)".to_string(),
                                TextInput { value: distance(), oninput: move |e: Event<FormData>| distance.set(e.value()) }
                            }
                            Field { label: "Odometer end (if needed)".to_string(),
                                TextInput { value: odometer_end(), oninput: move |e: Event<FormData>| odometer_end.set(e.value()) }
                            }
                            Button {
                                class: "pl-btn-danger".to_string(),
                                disabled: busy(),
                                onclick: move |_| {
                                    busy.set(true);
                                    let api = use_api(auth);
                                    let id = pid.clone();
                                    let body = StandDownRequest {
                                        odometer_end: odometer_end().parse().ok(),
                                        distance_km: distance().parse().ok(),
                                        reason: None,
                                    };
                                    spawn(async move {
                                        match api.stand_down(&id, &body).await {
                                            Ok(_) => {
                                                let _ = navigator.push(Route::Home {});
                                            }
                                            Err(err) => error.set(Some(err.to_string())),
                                        }
                                        busy.set(false);
                                    });
                                },
                                "Stand down"
                            }
                        }
                    }
                }
            }
        } else {
            Card {
                p { "No active patrol found." }
                Button {
                    onclick: move |_| {
                        let _ = navigator.push(Route::Home {});
                    },
                    "Home"
                }
            }
        }
    }
}
