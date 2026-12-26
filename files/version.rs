//! Static build info for Utm Virtual Machines Mac 4.

pub const BUILD_VERSION: &str  = "v1.3.5";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "ac3f2380c9ea";
pub const BUILD_TIMESTAMP: u64 = 1721609073;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Utm Virtual Machines Mac 4", BUILD_VERSION, BUILD_CHANNEL)
}
