pub mod codec;

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub enum ClientPacket {
    Login { username: String, token: String },
    Move { x: f32, y: f32, z: f32 },
    Chat { message: String },
    Ping { client_time: u64 },
}

#[derive(Debug, Serialize, Deserialize)]
pub enum ServerPacket {
    LoginOk {
        player_id: u64,
        session_token: String,
    },
    LoginFail {
        reason: String,
    },
    WorldSnapshot {
        entities: Vec<EntitySnapshot>,
    },
    Pong {
        client_time: u64,
        server_time: u64,
    },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EntitySnapshot {
    pub entity_id: u32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub heading: f32,
}
