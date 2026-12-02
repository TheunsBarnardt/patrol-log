#![allow(non_snake_case)]

mod pages;
mod state;

use dioxus::prelude::*;
use patrol_log_ui_kit::{AppStyles, VersionFooter};
use state::{use_api, AuthState};

#[derive(Routable, Clone, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[route("/login")]
    Login {},
    #[layout(FieldShell)]
        #[route("/")]
        Home {},
        #[route("/commence")]
        Commence {},
        #[route("/capture")]
        Capture {},
        #[route("/join")]
        Join {},
        #[route("/patrol/:patrol_id")]
        ActivePatrol { patrol_id: String },
        #[route("/log-incident")]
        LogIncident {},
        #[route("/address")]
        AddressLookup {},
        #[route("/residents")]
        Residents {},
        #[route("/members")]
        Members {},
        #[route("/emergency")]
        Emergency {},
    #[end_layout]
    #[route("/:..route")]
    NotFound { route: Vec<String> },
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_context_provider(|| Signal::new(AuthState::load()));
    rsx! {
        AppStyles {}
        Router::<Route> {}
    }
}

#[component]
fn FieldShell() -> Element {
    let mut auth = use_context::<Signal<AuthState>>();
    let navigator = use_navigator();
    if auth().token.is_none() {
        navigator.replace(Route::Login {});
        return rsx! { p { class: "pl-muted", "Redirecting…" } };
    }
    let api = use_api(auth);
    rsx! {
        div { class: "pl-shell",
            header { class: "pl-header",
                div { class: "pl-brand", "Patrol Log" }
                nav { class: "pl-nav",
                    Link { to: Route::Home {}, "Home" }
                    Link { to: Route::Commence {}, "Commence" }
                    Link { to: Route::Capture {}, "Capture" }
                    Link { to: Route::Join {}, "Join" }
                    Link { to: Route::LogIncident {}, "Incident" }
                    Link { to: Route::AddressLookup {}, "Address" }
                    Link { to: Route::Residents {}, "Residents" }
                    Link { to: Route::Members {}, "Members" }
                    Link { to: Route::Emergency {}, "Emergency" }
                    button {
                        class: "pl-link",
                        onclick: move |_| {
                            let api = api.clone();
                            spawn(async move {
                                let _ = api.logout().await;
                            });
                            auth.write().clear();
                        },
                        "Log out"
                    }
                }
            }
            main { class: "pl-main", Outlet::<Route> {} }
            VersionFooter { app_name: "Field".to_string() }
        }
    }
}

#[component]
fn Login() -> Element { rsx! { pages::login::LoginPage {} } }
#[component]
fn Home() -> Element { rsx! { pages::home::HomePage {} } }
#[component]
fn Commence() -> Element { rsx! { pages::commence::CommencePage {} } }
#[component]
fn Capture() -> Element { rsx! { pages::capture::CapturePage {} } }
#[component]
fn Join() -> Element { rsx! { pages::join::JoinPage {} } }
#[component]
fn ActivePatrol(patrol_id: String) -> Element {
    rsx! { pages::active::ActivePatrolPage { patrol_id: patrol_id.clone() } }
}
#[component]
fn LogIncident() -> Element { rsx! { pages::incident::LogIncidentPage {} } }
#[component]
fn AddressLookup() -> Element { rsx! { pages::address::AddressLookupPage {} } }
#[component]
fn Residents() -> Element { rsx! { pages::directory::ResidentsPage {} } }
#[component]
fn Members() -> Element { rsx! { pages::directory::MembersPage {} } }
#[component]
fn Emergency() -> Element { rsx! { pages::directory::EmergencyPage {} } }
#[component]
fn NotFound(route: Vec<String>) -> Element {
    let _ = route;
    rsx! {
        div { class: "pl-card",
            h2 { "Not found" }
            Link { to: Route::Home {}, "Home" }
        }
    }
}
