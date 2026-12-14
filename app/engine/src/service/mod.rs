pub mod windows;
pub mod macos;
pub mod linux;

use tracing::info;

pub fn install_service() -> Result<(), String> {
    info!("Installing NexGuard Engine as an OS Service...");

    #[cfg(target_os = "windows")]
    return windows::install();

    #[cfg(target_os = "macos")]
    return macos::install();

    #[cfg(target_os = "linux")]
    return linux::install();
}

pub fn uninstall_service() -> Result<(), String> {
    info!("Uninstalling NexGuard Engine OS Service...");

    #[cfg(target_os = "windows")]
    return windows::uninstall();

    #[cfg(target_os = "macos")]
    return macos::uninstall();

    #[cfg(target_os = "linux")]
    return linux::uninstall();
}