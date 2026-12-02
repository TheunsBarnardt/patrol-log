use crate::state::{use_api, AuthState};
use dioxus::prelude::*;
use patrol_log_platform::dial_phone;
use patrol_log_ui_kit::{Button, Card, ErrorText, Field, PageHeader, Spinner, TextInput};

#[component]
pub fn ResidentsPage() -> Element {
    let auth = use_context::<Signal<AuthState>>();
    let mut q = use_signal(|| String::new());
    let mut error = use_signal(|| Option::<String>::None);
    let mut loading = use_signal(|| true);
    let mut rows = use_signal(|| Vec::<(String, String, String)>::new());

    let load = move || {
        let api = use_api(auth);
        let query = q();
        spawn(async move {
            loading.set(true);
            match api
                .residents(Some(query.as_str()).filter(|s| !s.is_empty()), None, Some(50))
                .await
            {
                Ok(r) => {
                    rows.set(
                        r.results
                            .into_iter()
                            .map(|x| (x.name, x.phone, x.address))
                            .collect(),
                    );
                    error.set(None);
                }
                Err(err) => error.set(Some(err.to_string())),
            }
            loading.set(false);
        });
    };

    use_effect(move || load());

    rsx! {
        PageHeader { title: "Residents".to_string(), subtitle: String::new() }
        Card {
            div { class: "pl-row",
                div { style: "flex:1;",
                    Field { label: "Search".to_string(),
                        TextInput {
                            value: q(),
                            oninput: move |e: Event<FormData>| q.set(e.value()),
                        }
                    }
                }
                Button { onclick: move |_| load(), "Search" }
            }
        }
        ErrorText { message: error().unwrap_or_default() }
        if loading() {
            Spinner {}
        } else {
            for (i, (name, phone, detail)) in rows().into_iter().enumerate() {
                {
                    let phone_btn = phone.clone();
                    let phone_label = phone.clone();
                    rsx! {
                        Card { key: "{i}",
                            h3 { "{name}" }
                            p { class: "pl-muted", "{detail}" }
                            if !phone.is_empty() {
                                Button {
                                    class: "pl-btn-secondary".to_string(),
                                    onclick: move |_| dial_phone(&phone_btn),
                                    "Call {phone_label}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn MembersPage() -> Element {
    let auth = use_context::<Signal<AuthState>>();
    let mut q = use_signal(|| String::new());
    let mut error = use_signal(|| Option::<String>::None);
    let mut loading = use_signal(|| true);
    let mut rows = use_signal(|| Vec::<(String, String, String)>::new());

    let load = move || {
        let api = use_api(auth);
        let query = q();
        spawn(async move {
            loading.set(true);
            match api
                .members(Some(query.as_str()).filter(|s| !s.is_empty()))
                .await
            {
                Ok(r) => {
                    rows.set(
                        r.results
                            .into_iter()
                            .map(|x| {
                                (
                                    format!("{} ({})", x.name, x.call_sign),
                                    x.phone,
                                    x.address,
                                )
                            })
                            .collect(),
                    );
                    error.set(None);
                }
                Err(err) => error.set(Some(err.to_string())),
            }
            loading.set(false);
        });
    };

    use_effect(move || load());

    rsx! {
        PageHeader { title: "Members".to_string(), subtitle: String::new() }
        Card {
            div { class: "pl-row",
                div { style: "flex:1;",
                    Field { label: "Search".to_string(),
                        TextInput {
                            value: q(),
                            oninput: move |e: Event<FormData>| q.set(e.value()),
                        }
                    }
                }
                Button { onclick: move |_| load(), "Search" }
            }
        }
        ErrorText { message: error().unwrap_or_default() }
        if loading() {
            Spinner {}
        } else {
            for (i, (name, phone, detail)) in rows().into_iter().enumerate() {
                {
                    let phone_btn = phone.clone();
                    let phone_label = phone.clone();
                    rsx! {
                        Card { key: "{i}",
                            h3 { "{name}" }
                            p { class: "pl-muted", "{detail}" }
                            if !phone.is_empty() {
                                Button {
                                    class: "pl-btn-secondary".to_string(),
                                    onclick: move |_| dial_phone(&phone_btn),
                                    "Call {phone_label}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn EmergencyPage() -> Element {
    let auth = use_context::<Signal<AuthState>>();
    let mut error = use_signal(|| Option::<String>::None);
    let mut loading = use_signal(|| true);
    let mut rows = use_signal(|| Vec::<(String, String, String)>::new());

    use_effect(move || {
        let api = use_api(auth);
        spawn(async move {
            loading.set(true);
            match api.emergency_contacts().await {
                Ok(r) => {
                    rows.set(
                        r.results
                            .into_iter()
                            .map(|x| (x.name, x.primary_number, x.address.unwrap_or_default()))
                            .collect(),
                    );
                    error.set(None);
                }
                Err(err) => error.set(Some(err.to_string())),
            }
            loading.set(false);
        });
    });

    rsx! {
        PageHeader { title: "Emergency contacts".to_string(), subtitle: String::new() }
        ErrorText { message: error().unwrap_or_default() }
        if loading() {
            Spinner {}
        } else {
            for (i, (name, phone, detail)) in rows().into_iter().enumerate() {
                {
                    let phone_btn = phone.clone();
                    let phone_label = phone.clone();
                    rsx! {
                        Card { key: "{i}",
                            h3 { "{name}" }
                            p { class: "pl-muted", "{detail}" }
                            if !phone.is_empty() {
                                Button {
                                    class: "pl-btn-secondary".to_string(),
                                    onclick: move |_| dial_phone(&phone_btn),
                                    "Call {phone_label}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
