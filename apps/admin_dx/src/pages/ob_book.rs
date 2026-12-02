use crate::state::{use_api, AuthState};
use dioxus::prelude::*;
use patrol_log_ui_kit::{Card, ErrorText, PageHeader, Spinner};

#[component]
pub fn ObBookPage() -> Element {
    let auth = use_context::<Signal<AuthState>>();
    let mut error = use_signal(|| Option::<String>::None);
    let mut loading = use_signal(|| true);
    let mut rows = use_signal(|| Vec::<serde_json::Value>::new());

    use_effect(move || {
        let api = use_api(auth);
        spawn(async move {
            loading.set(true);
            match api.admin_get::<serde_json::Value>("/admin/ob/entries?limit=40").await {
                Ok(data) => {
                    let list = data
                        .get("results")
                        .or_else(|| data.get("entries"))
                        .and_then(|v| v.as_array())
                        .cloned()
                        .unwrap_or_default();
                    rows.set(list);
                    error.set(None);
                }
                Err(err) => error.set(Some(err.to_string())),
            }
            loading.set(false);
        });
    });

    rsx! {
        PageHeader {
            title: "Occurrence book".to_string(),
            subtitle: "Recent OB entries (Needle AI training unchanged on API)".to_string(),
        }
        ErrorText { message: error().unwrap_or_default() }
        if loading() { Spinner {} }
        else {
            Card {
                table { class: "pl-table",
                    thead {
                        tr { th { "OB #" } th { "Category" } th { "Status" } th { "When" } }
                    }
                    tbody {
                        for (i, row) in rows().into_iter().enumerate() {
                            tr { key: "{i}",
                                td { "{row.get(\"obNumber\").or(row.get(\"ob_number\")).and_then(|v| v.as_str()).unwrap_or(\"-\")}" }
                                td { "{row.get(\"category\").and_then(|v| v.as_str()).unwrap_or(\"-\")}" }
                                td { "{row.get(\"status\").and_then(|v| v.as_str()).unwrap_or(\"-\")}" }
                                td { "{row.get(\"occurredAt\").or(row.get(\"createdAt\")).and_then(|v| v.as_str()).unwrap_or(\"-\")}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
