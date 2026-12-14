use tracing::info;

pub fn print_openvpn_info() {
    info!("OpenVPN Compatibility layer loaded. Requires .ovpn profile.");
    // OpenVPN uses a completely different handshake (TLS + SSL)
    // We would use the `openvpn-plugin` crate to bridge this.
}