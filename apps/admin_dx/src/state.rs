use dioxus::prelude::*;
use patrol_log_platform::{api_base_url, PlatformHttp, PlatformStore};
use patrol_log_shared::{ApiClient, PatrollerProfile};

#[derive(Clone, Default)]
pub struct AuthState {
    pub token: Option<String>,
    pub profile: Option<PatrollerProfile>,
}

impl AuthState {
    pub fn load() -> Self {
        let store = PlatformStore;
        Self {
            token: store.get_token(),
            profile: store.get_profile(),
        }
    }

    pub fn set_session(&mut self, token: String, profile: PatrollerProfile) {
        let store = PlatformStore;
        store.set_token(&token);
        store.set_profile(&profile);
        self.token = Some(token);
        self.profile = Some(profile);
    }

    pub fn clear(&mut self) {
        PlatformStore.clear_session();
        self.token = None;
        self.profile = None;
    }
}

/// Token is read from platform storage (Send-safe), not from a Dioxus Signal.
pub fn use_api(_auth: Signal<AuthState>) -> ApiClient<PlatformHttp> {
    ApiClient::new(
        PlatformHttp,
        api_base_url(),
        || PlatformStore.get_token(),
        || {
            PlatformStore.clear_session();
        },
    )
}
