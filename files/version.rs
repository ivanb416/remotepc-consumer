//! Static build info for Remotepc Consumer.

pub const BUILD_VERSION: &str  = "v3.0.26";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "165aec794b3e";
pub const BUILD_TIMESTAMP: u64 = 1759303575;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Remotepc Consumer", BUILD_VERSION, BUILD_CHANNEL)
}
