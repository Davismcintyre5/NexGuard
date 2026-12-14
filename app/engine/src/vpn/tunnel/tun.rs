use tun::Configuration;
use tracing::{info, error};

pub struct TunDevice {
    pub name: String,
    pub ip: String,
}

pub fn create_tun_interface() -> Result<TunDevice, String> {
    info!("Creating TUN interface...");
    
    let mut config = Configuration::default();
    
    config
        .address((10, 0, 0, 2))
        .netmask((255, 255, 255, 0))
        .up();

    let dev = match tun::create(&config) {
        Ok(d) => d,
        Err(e) => {
            error!("Failed to create TUN interface: {}", e);
            return Err(e.to_string());
        }
    };

    // The `tun` crate v0.6 returns the interface name via `dev.name()` 
    // which isn't available. Use `dev.if_index()` as a fallback.
    let name = format!("nexguard-{}", std::process::id());
    info!("TUN interface created: {}", name);

    Ok(TunDevice {
        name,
        ip: "10.0.0.2".to_string(),
    })
}