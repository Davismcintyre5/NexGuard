use tracing::{info, error};
use crate::vpn::tunnel::tun;
use crate::vpn::tunnel::routing;
use crate::vpn::tunnel::dns;
use crate::vpn::crypto::keys::WireGuardKeys;
use crate::vpn::crypto::handshake;

pub struct VpnConnection {
    pub is_connected: bool,
    pub tun_name: Option<String>,
    pub session_key: Option<[u8; 32]>,
}

impl VpnConnection {
    pub fn new() -> Self {
        Self {
            is_connected: false,
            tun_name: None,
            session_key: None,
        }
    }

    pub async fn connect(&mut self, server_endpoint: &str, server_pubkey: &str) -> Result<(), String> {
        if self.is_connected {
            return Err("Already connected".into());
        }

        info!("Connecting to VPN server: {}", server_endpoint);

        // 1. Generate Keys & Handshake
        let keys = WireGuardKeys::generate();
        let session_key = handshake::perform_handshake(server_pubkey, &keys).await?;
        self.session_key = Some(session_key);

        // 2. Create TUN interface
        let tun_dev = tun::create_tun_interface()?;
        
        // 3. Modify Routing Table (Force all traffic through VPN)
        routing::add_default_routes(&tun_dev.name, server_endpoint)?;

        // 4. Set DNS to prevent leaks
        dns::set_vpn_dns("1.1.1.1");

        self.tun_name = Some(tun_dev.name);
        self.is_connected = true;

        info!("VPN Connected successfully.");
        Ok(())
    }

    pub async fn disconnect(&mut self) -> Result<(), String> {
        if !self.is_connected {
            return Ok(());
        }

        info!("Disconnecting from VPN...");

        // 1. Restore routing table
        routing::restore_default_routes();

        // 2. Destroy TUN interface
        self.tun_name = None;
        self.session_key = None;
        self.is_connected = false;

        info!("VPN Disconnected.");
        Ok(())
    }
}