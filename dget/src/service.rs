use std::net::UdpSocket;

use dftp::{packet::Packet, traits::ByteSerializable};

use crate::error::DgetError;

pub struct Service {}
impl Service {
    pub fn run() -> Result<(), DgetError> {
        // TODO: a UDP receiver loop thread and a Notify thread
        let udp_socket = UdpSocket::bind("127.0.0.1:34254")?;
        let mut udp_buffer = [0u8; u16::MAX as usize];
        loop {
            let (length, origin) = udp_socket.recv_from(&mut udp_buffer)?;
            println!("UDP packet received -- length: {length} -- y: {origin} --");
            println!("{}", String::from_utf8_lossy(&udp_buffer));

            let packet = match Packet::deserialize(&udp_buffer[0..length]) {
                Ok(packet) => packet,
                Err(e) => {
                    println!("PACKET DESERIALIZATION ERROR : {e}");
                    continue;
                }
            };

            println!("{}", packet.header.header_checksum);
            println!("{}", packet.header.payload_checksum);
            println!("{}", packet.header.payload_code);
            println!("{}", packet.header.payload_length);
        }
    }
}
