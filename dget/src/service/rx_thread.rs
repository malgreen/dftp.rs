use std::net::UdpSocket;

use dftp::{header::Header, packet::Packet, payload::Payload, traits::ByteSerializable};

use crate::error::DgetError;

pub struct RxThread;

impl RxThread {
    pub fn run() -> Result<(), DgetError> {
        let udp_socket = UdpSocket::bind("127.0.0.1:34254")?;
        let mut udp_buffer = [0u8; u16::MAX as usize];
        loop {
            let (length, origin) = udp_socket.recv_from(&mut udp_buffer)?;
            println!("UDP packet received -- length: {length} -- y: {origin} --");
            println!("{}", String::from_utf8_lossy(&udp_buffer));

            let packet = match Packet::from_bytes(&udp_buffer[0..length]) {
                Ok(packet) => packet,
                Err(e) => {
                    let nack_packet = Self::build_ack_or_nack_packet(true);
                    let mut nack_buffer = vec![0u8; nack_packet.size_in_bytes()];
                    nack_packet.to_bytes_buffer(&mut nack_buffer)?;
                    udp_socket.send_to(&nack_buffer, origin)?;
                    println!("PACKET DESERIALIZATION ERROR : {e}");
                    continue;
                }
            };

            let ack_packet = Self::build_ack_or_nack_packet(false);
            let mut ack_buffer = vec![0u8; ack_packet.size_in_bytes()];
            ack_packet.to_bytes_buffer(&mut ack_buffer)?;
            udp_socket.send_to(&ack_buffer, origin)?;

            // HANDLE PAYLOAD, i.e. MATCH PAYLOAD CODE

            println!("{}", packet.header.header_checksum);
            println!("{}", packet.header.payload_checksum);
            println!("{}", packet.header.payload_code);
            println!("{}", packet.header.payload_length);
        }
    }

    fn build_ack_or_nack_packet(negative: bool) -> Packet {
        let payload = if negative {
            Payload::Nack
        } else {
            Payload::Ack
        };
        let payload_buffer = [];

        let header = Header::for_payload(&payload, &payload_buffer);

        Packet { header, payload }
    }
}
