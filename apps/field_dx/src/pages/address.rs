use crate::state::{use_api, AuthState};
use dioxus::prelude::*;
use patrol_log_ui_kit::{Button, Card, ErrorText, Field, PageHeader, TextInput};

#[component]
pub fn AddressLookupPage() -> Element {
    let auth = use_context::<Signal<AuthState>>();
    let mut q = use_signal(|| String::new());
    let mut error = use_signal(|| Option::<String>::None);
    let mut result = use_signal(|| Option::<patrol_log_shared::AddressLookupResult>::None);
    let mut busy = use_signal(|| false);

    rsx! {
        PageHeader { title: "Address lookup".to_string(), subtitle: String::new() }
        Card {
            div { class: "pl-stack",
                Field { label: "Search".to_string(),
                    TextInput { value: q(), oninput: move |e: Event<FormData>| q.set(e.value()) }
                }
                Button {
                    disabled: busy(),
                    onclick: move |_| {
                        busy.set(true);
                        let api = use_api(auth);
                        let query = q();
                        spawn(async move {
                            match api.lookup_address(&query).await {
                                Ok(res) => {
                                    result.set(Some(res));
                                    error.set(None);
                                }
                                Err(err) => error.set(Some(err.to_string())),
                            }
                            busy.set(false);
                        });
                    },
                    "Search"
                }
                ErrorText { message: error().unwrap_or_default() }
                if let Some(res) = result() {
                    p { class: "pl-muted", "Vehicles: {res.vehicles.len()} · Persons: {res.persons.len()}" }
                    pre { style: "white-space: pre-wrap; font-size: 0.8rem;",
                        "{serde_json::to_string_pretty(&res).unwrap_or_default()}"
                    }
                }
            }
        }
    }
}
