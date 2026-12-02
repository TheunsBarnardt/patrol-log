use crate::state::{use_api, AuthState};
use dioxus::prelude::*;
use patrol_log_ui_kit::{Card, ErrorText, PageHeader, Spinner};

#[component]
pub fn PatrolsPage() -> Element {
    let auth = use_context::<Signal<AuthState>>();
    let mut error = use_signal(|| Option::<String>::None);
    let mut loading = use_signal(|| true);
    let mut rows = use_signal(|| Vec::<serde_json::Value>::new());

    use_effect(move || {
        let api = use_api(auth);
        spawn(async move {
            loading.set(true);
            match api
                .admin_get::<serde_json::Value>("/admin/patrols?limit=50")
                .await
            {
                Ok(data) => {
                    let list = data
                        .get("results")
                        .or_else(|| data.get("patrols"))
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
        PageHeader { title: "Patrols".to_string(), subtitle: "Recent patrol activity".to_string() }
        ErrorText { message: error().unwrap_or_default() }
        if loading() {
            Spinner {}
        } else {
            Card {
                table { class: "pl-table",
                    thead {
                        tr {
                            th { "ID" }
                            th { "Primary" }
                            th { "Type" }
                            th { "State" }
                            th { "Start" }
                        }
                    }
                    tbody {
                        for (i, row) in rows().into_iter().enumerate() {
                            tr {
                                key: "{i}",
                                td { "{row.get(\"id\").or(row.get(\"patrol_id\")).and_then(|v| v.as_str()).unwrap_or(\"-\")}" }
                                td { "{row.get(\"primaryCallSign\").or(row.get(\"primary_patroller_call_sign\")).and_then(|v| v.as_str()).unwrap_or(\"-\")}" }
                                td { "{row.get(\"patrolType\").or(row.get(\"patrol_type\")).and_then(|v| v.as_str()).unwrap_or(\"-\")}" }
                                td { "{row.get(\"state\").and_then(|v| v.as_str()).unwrap_or(\"-\")}" }
                                td { "{row.get(\"startTime\").or(row.get(\"start_time\")).and_then(|v| v.as_str()).unwrap_or(\"-\")}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
