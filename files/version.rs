//! Static build info for Baby Audio Magic Dice.

pub const BUILD_VERSION: &str  = "v2.9.21";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "d59f6fa4a767";
pub const BUILD_TIMESTAMP: u64 = 1709949918;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Baby Audio Magic Dice", BUILD_VERSION, BUILD_CHANNEL)
}
