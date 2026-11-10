use std::net::UdpSocket;

use crate::error::DgetError;

pub struct Service {}

impl Service {
    pub fn run() -> Result<(), DgetError> {
        let udp_socket = UdpSocket::bind("127.0.0.1:34254")?;
        let mut udp_buffer = [0u8; u16::MAX as usize];
        loop {
            let (length, origin) = udp_socket.recv_from(&mut udp_buffer)?;
            println!("UDP packet received -- length: {length} -- y: {origin} --");
            println!("{}", String::from_utf8_lossy(&udp_buffer));
        }
    }
}
