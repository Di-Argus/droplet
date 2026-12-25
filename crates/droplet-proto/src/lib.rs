use serde::{Deserialize, Serialize};
use std::net::SocketAddr;

pub const PROTOCOL_VERSION: u8 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NatType {
    // Cone NAT
    Easy, 
    // Symmetric NAT
    Hard, 
    //STUN failed
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeerInfo {
    pub peer_id: String, 
    pub nat_type: NatType,
    pub public_addr: SocketAddr,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Envelope{
    pub version: u8, 
    pub packet: Packet,
}


#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum Packet {
    Register { peer: PeerInfo },

    Ping { seq: u64 },

    Pong { seq: u64 },

    Chat { from: String, text: String },
}
