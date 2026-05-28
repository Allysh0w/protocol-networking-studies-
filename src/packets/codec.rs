use bytes::{Buf, BufMut, Bytes, BytesMut};

pub const HEADER_SIZE: usize = 6; // 4 bytes for length, 2 bytes for packet_id

pub struct PacketCodec;

impl PacketCodec {
    pub fn encode(packet_id: u16, payload: &[u8]) -> Bytes {
        let total_len = (payload.len() + 2) as u32; // payload + packet_id
        let mut buf = BytesMut::with_capacity(4 + total_len as usize);
        buf.put_u32(total_len);
        buf.put_u16(packet_id);
        buf.put_slice(payload);
        buf.freeze()
    }

    pub fn decode(buf: &mut BytesMut) -> Option<(u16, Bytes)> {
        if buf.len() < 4 {
            return None;
        }
        let len = u32::from_be_bytes(buf[..4].try_into().unwrap()) as usize;
        if buf.len() < 4 + len {
            return None;
        } // not enough data yet
        buf.advance(4);
        let packet_id = buf.get_u16();
        let payload = buf.split_to(len - 2).freeze();
        Some((packet_id, payload))
    }
}

// ---------------------------------------------- Unit tests ----------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;
    use crate::packets::ClientPacket;
    use bytes::BytesMut;

    #[test]
    // Proves the full encode→decode→deserialize pipeline works end to end.
    fn round_trip_login_packet() {
        let packet = ClientPacket::Login {
            username: "hero".to_string(),
            token: "abc123".to_string(),
        };
        let payload = bincode::serialize(&packet).unwrap();
        let encoded = PacketCodec::encode(1, &payload);
        let mut buf = BytesMut::from(&encoded[..]);
        let (packet_id, decoded_payload) = PacketCodec::decode(&mut buf).unwrap();
        let decoded: ClientPacket = bincode::deserialize(&decoded_payload).unwrap();
        assert_eq!(packet_id, 1);
        assert!(matches!(decoded, ClientPacket::Login { username, .. } if username == "hero"));
    }

    // TCP can deliver an empty buffer before any data arrives — must return None, not panic.
    #[test]
    fn empty_buffer_returns_none() {
        let mut buf = BytesMut::new();
        assert!(PacketCodec::decode(&mut buf).is_none());
    }

    // TCP can split packets mid-header — must wait for more data, not crash
    #[test]
    fn partial_header_returns_none() {
        let mut buf = BytesMut::from(&[0x00, 0x00][..]); // only 2 bytes, need 4
        assert!(PacketCodec::decode(&mut buf).is_none());
    }

    // A client could lie about the payload length — must return None, not read out of bounds
    #[test]
    fn length_claims_more_than_available_returns_none() {
        // header says 1000 bytes but buffer only has 10
        let mut buf = BytesMut::from(&[0x00, 0x00, 0x03, 0xE8, 0x00, 0x01, 0x00, 0x00][..]);
        assert!(PacketCodec::decode(&mut buf).is_none());
    }

    // Malicious or buggy clients send garbage — the server must survive without panicking
    #[test]
    fn random_garbage_does_not_panic() {
        let garbage: Vec<u8> = (0..=255u8).cycle().take(64).collect();
        let mut buf = BytesMut::from(&garbage[..]);
        let _ = PacketCodec::decode(&mut buf); // must not panic, result doesn't matter
    }
}
