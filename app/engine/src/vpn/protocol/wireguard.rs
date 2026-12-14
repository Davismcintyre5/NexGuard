use serde::{Deserialize, Serialize};
use tracing::info;

/// WireGuard message types
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MessageType {
    HandshakeInitiation = 1,
    HandshakeResponse = 2,
    CookieReply = 3,
    TransportData = 4,
}

/// A raw WireGuard packet (Header + Encrypted Payload)
#[derive(Debug, Serialize, Deserialize)]
pub struct WireGuardPacket {
    pub msg_type: u8,
    pub reserved: [u8; 3],
    pub sender_index: u32,
    pub payload: Vec<u8>,
}

impl WireGuardPacket {
    /// Creates a new Transport Data packet containing encrypted IP traffic.
    pub fn new_transport(sender_index: u32, encrypted_payload: Vec<u8>) -> Self {
        Self {
            msg_type: MessageType::TransportData as u8,
            reserved: [0, 0, 0],
            sender_index,
            payload: encrypted_payload,
        }
    }

    /// Serializes the packet into bytes ready to be sent over UDP.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(16 + self.payload.len());
        buf.push(self.msg_type);
        buf.extend_from_slice(&self.reserved);
        buf.extend_from_slice(&self.sender_index.to_le_bytes());
        buf.extend_from_slice(&self.payload);
        buf
    }

    /// Parses a raw UDP packet into a WireGuardPacket.
    pub fn from_bytes(data: &[u8]) -> Option<Self> {
        if data.len() < 8 {
            return None;
        }

        let msg_type = data[0];
        let mut reserved = [0u8; 3];
        reserved.copy_from_slice(&data[1..4]);
        let mut index_bytes = [0u8; 4];
        index_bytes.copy_from_slice(&data[4..8]);
        let sender_index = u32::from_le_bytes(index_bytes);
        let payload = data[8..].to_vec();

        Some(Self {
            msg_type,
            reserved,
            sender_index,
            payload,
        })
    }
}

pub fn print_protocol_info() {
    info!("WireGuard Protocol v1 initialized. Listening on UDP port 51820.");
}