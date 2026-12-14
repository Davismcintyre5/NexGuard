use tracing::info;
use serde_json::json;
use netstat2::{get_sockets_info, AddressFamilyFlags, ProtocolFlags, ProtocolSocketInfo};

/// Returns a list of all active TCP/UDP connections on the machine.
pub fn get_active_connections() -> Vec<serde_json::Value> {
    let mut connections = Vec::new();

    let af_flags = AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6;
    let proto_flags = ProtocolFlags::TCP | ProtocolFlags::UDP;

    if let Ok(sockets) = get_sockets_info(af_flags, proto_flags) {
        for socket in sockets {
            let (proto, local, remote, state) = match socket.protocol_socket_info {
                ProtocolSocketInfo::Tcp(tcp) => (
                    "TCP",
                    format!("{}:{}", tcp.local_addr, tcp.local_port),
                    format!("{}:{}", tcp.remote_addr, tcp.remote_port),
                    format!("{:?}", tcp.state),
                ),
                ProtocolSocketInfo::Udp(udp) => (
                    "UDP",
                    format!("{}:{}", udp.local_addr, udp.local_port),
                    "*:*".to_string(),
                    "N/A".to_string(),
                ),
            };

            let pid = socket.associated_pids.first().copied().unwrap_or(0);

            connections.push(json!({
                "protocol": proto,
                "local_address": local,
                "remote_address": remote,
                "state": state,
                "pid": pid
            }));
        }
    }

    info!("Found {} active network connections.", connections.len());
    connections
}