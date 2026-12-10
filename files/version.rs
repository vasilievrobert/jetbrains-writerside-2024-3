//! Static build info for Jetbrains Writerside 2024 3.

pub const BUILD_VERSION: &str  = "v2.2.20";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "2df2e6d320b5";
pub const BUILD_TIMESTAMP: u64 = 1727577688;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Jetbrains Writerside 2024 3", BUILD_VERSION, BUILD_CHANNEL)
}
