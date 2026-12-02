use crate::state::{use_api, AuthState};
use dioxus::prelude::*;
use patrol_log_ui_kit::{Card, ErrorText, PageHeader, Spinner};

#[component]
pub fn DevicesPage() -> Element {
    let auth = use_context::<Signal<AuthState>>();
    let mut error = use_signal(|| Option::<String>::None);
    let mut loading = use_signal(|| true);
    let mut rows = use_signal(|| Vec::<serde_json::Value>::new());

    use_effect(move || {
        let api = use_api(auth);
        spawn(async move {
            loading.set(true);
            match api.admin_get::<serde_json::Value>("/admin/devices").await {
                Ok(data) => {
                    let list = data
                        .get("results")
                        .or_else(|| data.get("devices"))
                        .and_then(|v| v.as_array())
                        .cloned()
                        .unwrap_or_default();
                    rows.set(list);
                }
                Err(err) => error.set(Some(err.to_string())),
            }
            loading.set(false);
        });
    });

    rsx! {
        PageHeader { title: "Devices".to_string(), subtitle: "Registered devices".to_string() }
        ErrorText { message: error().unwrap_or_default() }
        if loading() { Spinner {} } else {
            Card {
                table { class: "pl-table",
                    thead { tr { th { "Device" } th { "Call sign" } th { "Status" } } }
                    tbody {
                        for (i, row) in rows().into_iter().enumerate() {
                            tr { key: "{i}",
                                td { "{row.get(\"deviceId\").or(row.get(\"id\")).and_then(|v| v.as_str()).unwrap_or(\"-\")}" }
                                td { "{row.get(\"callSign\").or(row.get(\"call_sign\")).and_then(|v| v.as_str()).unwrap_or(\"-\")}" }
                                td { "{row.get(\"status\").and_then(|v| v.as_str()).unwrap_or(\"-\")}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
