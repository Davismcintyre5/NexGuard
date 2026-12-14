pub mod windows;
pub mod linux;
pub mod macos;

use crate::firewall::FirewallRule;

/// Detects the current OS and applies the firewall rules.
pub fn apply_os_rules(rules: &[FirewallRule]) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    return windows::apply_rules(rules);

    #[cfg(target_os = "linux")]
    return linux::apply_rules(rules);

    #[cfg(target_os = "macos")]
    return macos::apply_rules(rules);

    #[allow(unreachable_code)]
    Err("Unsupported OS".into())
}

/// Resets the OS firewall to its default state (removes all NexGuard rules).
pub fn reset_os_rules() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    return windows::reset_rules();

    #[cfg(target_os = "linux")]
    return linux::reset_rules();

    #[cfg(target_os = "macos")]
    return macos::reset_rules();

    #[allow(unreachable_code)]
    Err("Unsupported OS".into())
}