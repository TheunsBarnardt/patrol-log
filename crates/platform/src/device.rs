//! Device helpers — no GPS in this cutover.

/// Open a `tel:` link when the platform supports it.
pub fn dial_phone(number: &str) {
    let cleaned: String = number
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '+')
        .collect();
    if cleaned.is_empty() {
        return;
    }
    #[cfg(feature = "web")]
    {
        if let Some(window) = web_sys::window() {
            let _ = window.location().set_href(&format!("tel:{cleaned}"));
        }
    }
    #[cfg(not(feature = "web"))]
    {
        let _ = cleaned;
        // Native dialer wiring lands with mobile packaging.
    }
}

/// Whether the runtime reports online (best-effort).
pub fn is_online() -> bool {
    #[cfg(feature = "web")]
    {
        web_sys::window()
            .map(|w| w.navigator().on_line())
            .unwrap_or(true)
    }
    #[cfg(not(feature = "web"))]
    {
        true
    }
}
