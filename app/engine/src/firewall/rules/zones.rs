use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NetworkZone {
    pub name: String,
    pub cidr: String, // e.g., "192.168.1.0/24"
    pub trusted: bool,
}

pub fn get_default_zones() -> Vec<NetworkZone> {
    vec![
        NetworkZone {
            name: "Local LAN".into(),
            cidr: "192.168.0.0/16".into(),
            trusted: true,
        },
        NetworkZone {
            name: "Private WAN".into(),
            cidr: "10.0.0.0/8".into(),
            trusted: true,
        },
        NetworkZone {
            name: "Loopback".into(),
            cidr: "127.0.0.1/32".into(),
            trusted: true,
        },
    ]
}

pub fn is_trusted_ip(ip: &str, zones: &[NetworkZone]) -> bool {
    // Simple string matching for now. 
    // In production, use the `ipnet` crate to do proper CIDR matching.
    for zone in zones {
        if zone.trusted && ip.starts_with(zone.cidr.split('.').next().unwrap_or("")) {
            return true;
        }
    }
    false
}