use crate::state::{use_api, AuthState};
use dioxus::prelude::*;
use patrol_log_ui_kit::{Card, ErrorText, PageHeader, Spinner};

#[component]
pub fn AuditLogPage() -> Element {
    let auth = use_context::<Signal<AuthState>>();
    let mut error = use_signal(|| Option::<String>::None);
    let mut loading = use_signal(|| true);
    let mut rows = use_signal(|| Vec::<serde_json::Value>::new());

    use_effect(move || {
        let api = use_api(auth);
        spawn(async move {
            loading.set(true);
            match api.admin_get::<serde_json::Value>("/admin/audit-log?limit=50").await {
                Ok(data) => {
                    let list = data
                        .get("results")
                        .or_else(|| data.get("entries"))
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
        PageHeader { title: "Audit log".to_string(), subtitle: String::new() }
        ErrorText { message: error().unwrap_or_default() }
        if loading() { Spinner {} } else {
            Card {
                table { class: "pl-table",
                    thead { tr { th { "Action" } th { "Actor" } th { "When" } } }
                    tbody {
                        for (i, row) in rows().into_iter().enumerate() {
                            tr { key: "{i}",
                                td { "{row.get(\"action\").and_then(|v| v.as_str()).unwrap_or(\"-\")}" }
                                td { "{row.get(\"actorCallSign\").or(row.get(\"actor\")).and_then(|v| v.as_str()).unwrap_or(\"-\")}" }
                                td { "{row.get(\"createdAt\").or(row.get(\"at\")).and_then(|v| v.as_str()).unwrap_or(\"-\")}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
