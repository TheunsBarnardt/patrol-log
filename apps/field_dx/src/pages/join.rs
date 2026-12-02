use crate::state::{use_api, AuthState};
use crate::Route;
use dioxus::prelude::*;
use patrol_log_ui_kit::{Button, Card, ErrorText, PageHeader, Spinner};

#[component]
pub fn JoinPage() -> Element {
    let auth = use_context::<Signal<AuthState>>();
    let mut error = use_signal(|| Option::<String>::None);
    let mut loading = use_signal(|| true);
    let mut rows = use_signal(|| Vec::<patrol_log_shared::JoinablePatrolSummary>::new());
    let navigator = use_navigator();

    use_effect(move || {
        let api = use_api(auth);
        spawn(async move {
            loading.set(true);
            match api.joinable_patrols().await {
                Ok(res) => {
                    rows.set(res.results);
                    error.set(None);
                }
                Err(err) => error.set(Some(err.to_string())),
            }
            loading.set(false);
        });
    });

    rsx! {
        PageHeader { title: "Join patrol".to_string(), subtitle: String::new() }
        ErrorText { message: error().unwrap_or_default() }
        if loading() { Spinner {} }
        else if rows().is_empty() {
            Card { p { class: "pl-muted", "No joinable patrols in your sector." } }
        } else {
            for p in rows() {
                Card {
                    key: "{p.patrol_id}",
                    h3 { "{p.primary_patroller_call_sign} · {p.patrol_type.label()}" }
                    p { class: "pl-muted", "{p.primary_patroller_name} · started {p.start_time} · {p.joined_count} joined" }
                    Button {
                        onclick: {
                            let id = p.patrol_id.clone();
                            move |_| {
                                let api = use_api(auth);
                                let id = id.clone();
                                spawn(async move {
                                    match api.join_patrol(&id).await {
                                        Ok(active) => {
                                            let _ = navigator.push(Route::ActivePatrol {
                                                patrol_id: active.patrol_id,
                                            });
                                        }
                                        Err(err) => error.set(Some(err.to_string())),
                                    }
                                });
                            }
                        },
                        "Join"
                    }
                }
            }
        }
    }
}
