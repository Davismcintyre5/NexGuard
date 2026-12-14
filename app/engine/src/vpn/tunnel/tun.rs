use tun::{Configuration, Device};
use tracing::{info, error};

pub struct TunDevice {
    pub name: String,
    pub ip: String,
}

pub fn create_tun_interface() -> Result<TunDevice, String> {
    info!("Creating TUN interface...");
    
    let mut config = Configuration::default();
    
    // Configure the interface IP
    config
        .address((10, 0, 0, 2))
        .netmask((255, 255, 255, 0))
        .up();

    #[cfg(target_os = "windows")]
    config.platform_config(|config| {
        config.ensure_root_privileges(true);
    });

    let dev = match tun::create(&config) {
        Ok(d) => d,
        Err(e) => {
            error!("Failed to create TUN interface: {}", e);
            return Err(e.to_string());
        }
    };

    let name = dev.tun_name().map_err(|e| e.to_string())?;
    info!("TUN interface created: {}", name);

    Ok(TunDevice {
        name,
        ip: "10.0.0.2".to_string(),
    })
}