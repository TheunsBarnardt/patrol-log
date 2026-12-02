//! Shared types and HTTP API client for Patrol Log (Rust/UI apps).
//! Wire format matches the existing Cloudflare Workers API.

mod api;
mod errors;
mod types;
mod version;

pub use api::*;
pub use errors::*;
pub use types::*;
pub use version::APP_VERSION;
