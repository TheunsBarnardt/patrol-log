use crate::state::{use_api, AuthState};
use crate::Route;
use dioxus::prelude::*;
use patrol_log_ui_kit::{Card, ErrorText, PageHeader, Spinner};

#[component]
pub fn SettingsPage(section: String) -> Element {
    let auth = use_context::<Signal<AuthState>>();
    let mut error = use_signal(|| Option::<String>::None);
    let mut loading = use_signal(|| true);
    let mut rows = use_signal(|| Vec::<serde_json::Value>::new());

    let path = match section.as_str() {
        "residents" => "/admin/residents?limit=50",
        "emergency" | "emergency-services" => "/admin/emergency-services",
        "vehicles" => "/admin/vehicles",
        "groups" => "/admin/groups",
        _ => "/admin/members?limit=50",
    };

    use_effect(move || {
        let api = use_api(auth);
        let path = path.to_string();
        spawn(async move {
            loading.set(true);
            match api.admin_get::<serde_json::Value>(&path).await {
                Ok(data) => {
                    let list = data
                        .get("results")
                        .and_then(|v| v.as_array())
                        .cloned()
                        .or_else(|| data.get("members").and_then(|v| v.as_array()).cloned())
                        .or_else(|| data.as_array().cloned())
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
            title: "Settings".to_string(),
            subtitle: "Directories (hotspots excluded from Rust UI)".to_string(),
        }
        nav { class: "pl-nav", style: "margin-bottom: 1rem;",
            Link { to: Route::SettingsSection { section: "members".to_string() }, "Members" }
            Link { to: Route::SettingsSection { section: "residents".to_string() }, "Residents" }
            Link { to: Route::SettingsSection { section: "emergency".to_string() }, "Emergency" }
            Link { to: Route::SettingsSection { section: "vehicles".to_string() }, "Vehicles" }
        }
        ErrorText { message: error().unwrap_or_default() }
        if loading() { Spinner {} }
        else {
            Card { title: section.clone(),
                table { class: "pl-table",
                    thead { tr { th { "Name / id" } th { "Detail" } } }
                    tbody {
                        for (i, row) in rows().into_iter().enumerate() {
                            tr { key: "{i}",
                                td {
                                    "{row.get(\"name\").or(row.get(\"callSign\")).or(row.get(\"call_sign\")).or(row.get(\"registration\")).and_then(|v| v.as_str()).unwrap_or(\"-\")}"
                                }
                                td {
                                    "{row.get(\"phone\").or(row.get(\"primaryNumber\")).or(row.get(\"address\")).or(row.get(\"description\")).and_then(|v| v.as_str()).unwrap_or(\"\")}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
