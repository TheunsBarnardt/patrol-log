use patrol_log_shared::PatrollerProfile;
use serde::{Deserialize, Serialize};

const TOKEN_KEY: &str = "patrol_log.device_token";
const PROFILE_KEY: &str = "patrol_log.profile";
const DEVICE_KEY: &str = "patrol_log.device_id";
const OUTBOX_KEY: &str = "patrol_log.outbox";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutboxItem {
    pub id: String,
    pub kind: String,
    pub payload: serde_json::Value,
    pub created_at: String,
}

pub trait SecureStore: Send + Sync {
    fn get(&self, key: &str) -> Option<String>;
    fn set(&self, key: &str, value: &str);
    fn remove(&self, key: &str);
}

#[derive(Clone, Default)]
pub struct PlatformStore;

impl SecureStore for PlatformStore {
    fn get(&self, key: &str) -> Option<String> {
        #[cfg(feature = "web")]
        {
            use gloo_storage::{LocalStorage, Storage};
            LocalStorage::get(key).ok()
        }
        #[cfg(not(feature = "web"))]
        {
            // Native: process-local fallback until Keychain/EncryptedSharedPreferences wired.
            static MAP: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<String, String>>> =
                std::sync::OnceLock::new();
            let map = MAP.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()));
            map.lock().ok()?.get(key).cloned()
        }
    }

    fn set(&self, key: &str, value: &str) {
        #[cfg(feature = "web")]
        {
            use gloo_storage::{LocalStorage, Storage};
            let _ = LocalStorage::set(key, value);
        }
        #[cfg(not(feature = "web"))]
        {
            static MAP: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<String, String>>> =
                std::sync::OnceLock::new();
            let map = MAP.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()));
            if let Ok(mut g) = map.lock() {
                g.insert(key.to_string(), value.to_string());
            }
        }
    }

    fn remove(&self, key: &str) {
        #[cfg(feature = "web")]
        {
            use gloo_storage::{LocalStorage, Storage};
            LocalStorage::delete(key);
        }
        #[cfg(not(feature = "web"))]
        {
            static MAP: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<String, String>>> =
                std::sync::OnceLock::new();
            let map = MAP.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()));
            if let Ok(mut g) = map.lock() {
                g.remove(key);
            }
        }
    }
}

impl PlatformStore {
    pub fn get_token(&self) -> Option<String> {
        self.get(TOKEN_KEY)
    }

    pub fn set_token(&self, token: &str) {
        self.set(TOKEN_KEY, token);
    }

    pub fn clear_token(&self) {
        self.remove(TOKEN_KEY);
    }

    pub fn get_profile(&self) -> Option<PatrollerProfile> {
        self.get(PROFILE_KEY)
            .and_then(|raw| serde_json::from_str(&raw).ok())
    }

    pub fn set_profile(&self, profile: &PatrollerProfile) {
        if let Ok(raw) = serde_json::to_string(profile) {
            self.set(PROFILE_KEY, &raw);
        }
    }

    pub fn clear_profile(&self) {
        self.remove(PROFILE_KEY);
    }

    pub fn clear_session(&self) {
        self.clear_token();
        self.clear_profile();
    }

    pub fn device_id(&self) -> String {
        if let Some(id) = self.get(DEVICE_KEY) {
            return id;
        }
        let id = format!("web-{}", uuid_lite());
        self.set(DEVICE_KEY, &id);
        id
    }

    pub fn load_outbox(&self) -> Vec<OutboxItem> {
        self.get(OUTBOX_KEY)
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    pub fn save_outbox(&self, items: &[OutboxItem]) {
        if let Ok(raw) = serde_json::to_string(items) {
            self.set(OUTBOX_KEY, &raw);
        }
    }

    pub fn push_outbox(&self, item: OutboxItem) {
        let mut items = self.load_outbox();
        items.push(item);
        self.save_outbox(&items);
    }
}

fn uuid_lite() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let t = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("{t:x}")
}
