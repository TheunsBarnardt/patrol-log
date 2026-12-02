use crate::state::{use_api, AuthState};
use dioxus::prelude::*;
use patrol_log_ui_kit::{Button, Card, ErrorText, PageHeader};

#[component]
pub fn ReportsPage() -> Element {
    let auth = use_context::<Signal<AuthState>>();
    let mut error = use_signal(|| Option::<String>::None);
    let mut info = use_signal(|| Option::<String>::None);

    rsx! {
        PageHeader {
            title: "Reports".to_string(),
            subtitle: "Export patrol summaries via admin API".to_string(),
        }
        ErrorText { message: error().unwrap_or_default() }
        if let Some(msg) = info() {
            p { class: "pl-ok", "{msg}" }
        }
        Card {
            div { class: "pl-row",
                Button {
                    onclick: move |_| {
                        let api = use_api(auth);
                        spawn(async move {
                            match api
                                .admin_get::<serde_json::Value>("/admin/reports/patrol-summary")
                                .await
                            {
                                Ok(data) => {
                                    info.set(Some(format!(
                                        "Loaded summary JSON ({} bytes). Browser download helpers can wrap this later.",
                                        data.to_string().len()
                                    )));
                                    error.set(None);
                                }
                                Err(err) => error.set(Some(err.to_string())),
                            }
                        });
                    },
                    "Load patrol summary"
                }
            }
        }
    }
}
