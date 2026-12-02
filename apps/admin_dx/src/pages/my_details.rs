use crate::state::{use_api, AuthState};
use dioxus::prelude::*;
use patrol_log_shared::ChangePasswordRequest;
use patrol_log_ui_kit::{Button, Card, ErrorText, Field, PageHeader, TextInput};

#[component]
pub fn MyDetailsPage() -> Element {
    let auth = use_context::<Signal<AuthState>>();
    let profile = auth().profile.clone();
    let mut current = use_signal(|| String::new());
    let mut next = use_signal(|| String::new());
    let mut error = use_signal(|| Option::<String>::None);
    let mut ok = use_signal(|| Option::<String>::None);

    rsx! {
        PageHeader { title: "My details".to_string(), subtitle: String::new() }
        if let Some(p) = profile {
            Card {
                p { strong { "{p.name}" } " · {p.call_sign}" }
                p { class: "pl-muted", "{p.access_level.as_str()} · {p.sector} · {p.organization}" }
            }
        }
        Card { title: "Change password".to_string(),
            div { class: "pl-stack",
                Field { label: "Current password".to_string(),
                    TextInput { r#type: "password".to_string(), value: current(), oninput: move |e: Event<FormData>| current.set(e.value()) }
                }
                Field { label: "New password".to_string(),
                    TextInput { r#type: "password".to_string(), value: next(), oninput: move |e: Event<FormData>| next.set(e.value()) }
                }
                ErrorText { message: error().unwrap_or_default() }
                if let Some(msg) = ok() { p { class: "pl-ok", "{msg}" } }
                Button {
                    onclick: move |_| {
                        let api = use_api(auth);
                        let body = ChangePasswordRequest {
                            current_password: current(),
                            new_password: next(),
                        };
                        spawn(async move {
                            match api.change_password(&body).await {
                                Ok(()) => {
                                    ok.set(Some("Password updated".to_string()));
                                    error.set(None);
                                    current.set(String::new());
                                    next.set(String::new());
                                }
                                Err(err) => error.set(Some(err.to_string())),
                            }
                        });
                    },
                    "Update password"
                }
            }
        }
    }
}
