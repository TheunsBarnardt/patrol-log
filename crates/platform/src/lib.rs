//! Platform traits and web/native implementations (no GPS in this cutover).

mod http;
mod storage;
mod device;

pub use device::*;
pub use http::*;
pub use storage::*;

/// Resolve API base URL for the current runtime.
pub fn api_base_url() -> String {
    #[cfg(feature = "web")]
    {
        if let Some(window) = web_sys::window() {
            if let Ok(loc) = window.location().hostname() {
                if loc == "localhost" || loc == "127.0.0.1" {
                    return "http://localhost:8787".into();
                }
            }
            if let Ok(origin) = window.location().origin() {
                return format!("{origin}/api");
            }
        }
        "/api".into()
    }
    #[cfg(not(feature = "web"))]
    {
        std::env::var("PATROL_LOG_API_BASE")
            .unwrap_or_else(|_| "http://localhost:8787".into())
    }
}
