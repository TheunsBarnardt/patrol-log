use crate::state::{use_api, AuthState};
use crate::Route;
use dioxus::prelude::*;
use patrol_log_platform::PlatformStore;
use patrol_log_shared::LoginRequest;
use patrol_log_ui_kit::{Button, Card, ErrorText, Field, TextInput, VersionFooter};

#[component]
pub fn LoginPage() -> Element {
    let mut auth = use_context::<Signal<AuthState>>();
    let mut call_sign = use_signal(|| String::new());
    let mut password = use_signal(|| String::new());
    let mut error = use_signal(|| Option::<String>::None);
    let mut busy = use_signal(|| false);
    let navigator = use_navigator();

    if auth().token.is_some() {
        navigator.replace(Route::Dashboard {});
        return rsx! { p { class: "pl-muted", "Redirecting…" } };
    }

    rsx! {
        div { class: "pl-shell",
            div { class: "pl-main pl-login",
                Card { title: "Admin login".to_string(),
                    form {
                        class: "pl-stack",
                        onsubmit: move |e| {
                            e.prevent_default();
                            if busy() { return; }
                            busy.set(true);
                            error.set(None);
                            let cs = call_sign();
                            let pw = password();
                            let api = use_api(auth);
                            let device_id = PlatformStore.device_id();
                            spawn(async move {
                                match api
                                    .login(&LoginRequest {
                                        call_sign: cs,
                                        password: pw,
                                        device_id,
                                    })
                                    .await
                                {
                                    Ok(res) => {
                                        auth.write().set_session(res.device_token, res.patroller);
                                        { let _ = navigator.push(Route::Dashboard {}); }
                                    }
                                    Err(err) => error.set(Some(err.to_string())),
                                }
                                busy.set(false);
                            });
                        },
                        Field { label: "Call sign".to_string(),
                            TextInput {
                                value: call_sign(),
                                placeholder: "e.g. WV46".to_string(),
                                oninput: move |e: Event<FormData>| call_sign.set(e.value()),
                            }
                        }
                        Field { label: "Password".to_string(),
                            TextInput {
                                r#type: "password".to_string(),
                                value: password(),
                                oninput: move |e: Event<FormData>| password.set(e.value()),
                            }
                        }
                        ErrorText { message: error().unwrap_or_default() }
                        Button { r#type: "submit".to_string(), disabled: busy(),
                            if busy() { "Signing in…" } else { "Sign in" }
                        }
                    }
                }
            }
            VersionFooter { app_name: "Admin".to_string() }
        }
    }
}
