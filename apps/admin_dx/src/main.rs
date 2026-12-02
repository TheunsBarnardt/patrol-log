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
    #[layout(AdminShell)]
        #[route("/")]
        Dashboard {},
        #[route("/patrols")]
        Patrols {},
        #[route("/ob-book")]
        ObBook {},
        #[route("/settings")]
        Settings {},
        #[route("/settings/:section")]
        SettingsSection { section: String },
        #[route("/reports")]
        Reports {},
        #[route("/sectors")]
        Sectors {},
        #[route("/devices")]
        Devices {},
        #[route("/audit-log")]
        AuditLog {},
        #[route("/system-backup")]
        SystemBackup {},
        #[route("/my-details")]
        MyDetails {},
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
fn AdminShell() -> Element {
    let mut auth = use_context::<Signal<AuthState>>();
    let snapshot = auth();
    let navigator = use_navigator();
    if snapshot.token.is_none() {
        navigator.replace(Route::Login {});
        return rsx! { p { class: "pl-muted", "Redirecting…" } };
    }
    let level = snapshot.profile.as_ref().map(|p| p.access_level);
    let is_ops = level.map(|l| l.is_ops()).unwrap_or(false);
    let is_sys = level.map(|l| l.is_system_admin()).unwrap_or(false);
    let api = use_api(auth);

    rsx! {
        div { class: "pl-shell",
            header { class: "pl-header",
                div { class: "pl-brand", "Patrol Log Admin" }
                nav { class: "pl-nav",
                    if is_ops {
                        Link { to: Route::Dashboard {}, "Dashboard" }
                        Link { to: Route::Patrols {}, "Patrols" }
                        Link { to: Route::ObBook {}, "OB Book" }
                        Link { to: Route::Settings {}, "Settings" }
                        Link { to: Route::Reports {}, "Reports" }
                    }
                    if is_sys {
                        Link { to: Route::Sectors {}, "Sectors" }
                        Link { to: Route::Devices {}, "Devices" }
                        Link { to: Route::AuditLog {}, "Audit" }
                        Link { to: Route::SystemBackup {}, "Backup" }
                    }
                    Link { to: Route::MyDetails {}, "My details" }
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
            VersionFooter { app_name: "Admin".to_string() }
        }
    }
}

#[component]
fn Login() -> Element {
    rsx! { pages::login::LoginPage {} }
}

#[component]
fn Dashboard() -> Element {
    rsx! { pages::dashboard::DashboardPage {} }
}

#[component]
fn Patrols() -> Element {
    rsx! { pages::patrols::PatrolsPage {} }
}

#[component]
fn ObBook() -> Element {
    rsx! { pages::ob_book::ObBookPage {} }
}

#[component]
fn Settings() -> Element {
    rsx! { pages::settings::SettingsPage { section: "members".to_string() } }
}

#[component]
fn SettingsSection(section: String) -> Element {
    rsx! { pages::settings::SettingsPage { section: section.clone() } }
}

#[component]
fn Reports() -> Element {
    rsx! { pages::reports::ReportsPage {} }
}

#[component]
fn Sectors() -> Element {
    rsx! { pages::sectors::SectorsPage {} }
}

#[component]
fn Devices() -> Element {
    rsx! { pages::devices::DevicesPage {} }
}

#[component]
fn AuditLog() -> Element {
    rsx! { pages::audit::AuditLogPage {} }
}

#[component]
fn SystemBackup() -> Element {
    rsx! { pages::backup::SystemBackupPage {} }
}

#[component]
fn MyDetails() -> Element {
    rsx! { pages::my_details::MyDetailsPage {} }
}

#[component]
fn NotFound(route: Vec<String>) -> Element {
    let _ = route;
    rsx! {
        div { class: "pl-card",
            h2 { "Not found" }
            Link { to: Route::Dashboard {}, "Back to dashboard" }
        }
    }
}
