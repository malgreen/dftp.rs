use std::{
    net::{IpAddr, SocketAddr, UdpSocket},
    time::Duration,
};

use dftp::{header::Header, packet::Packet, payload::Payload, traits::ByteSerializable};
use log::{debug, warn};

use crate::error::DgetError::{self, WrongPeerAddr};

pub mod paths;
pub mod query;
pub mod register;
pub mod transfer;

pub const UDP_RECV_PORT: u16 = 59060;
pub const UDP_TIMEOUT: Duration = Duration::from_secs(5);
pub const FS_DEBOUNCE_DURATION: Duration = Duration::from_secs(1);

pub fn send_packet_wait_for_ack(packet: &Packet, to_ip_address: &IpAddr) -> Result<(), DgetError> {
    let mut packet_buffer = vec![0u8; packet.size_in_bytes()];
    packet.to_bytes_buffer(&mut packet_buffer)?;
    packet_buffer.shrink_to_fit();

    let socket = UdpSocket::bind("0.0.0.0:0")?;
    // socket.set_write_timeout(Some(UDP_TIMEOUT))?;
    socket.set_read_timeout(Some(UDP_TIMEOUT))?;
    let to_sock_addr = SocketAddr::new(*to_ip_address, UDP_RECV_PORT);
    let received_ack = false;
    while !received_ack {
        socket.send_to(&packet_buffer, to_sock_addr)?;
        debug!(
            "waiting for acknowledgement for {} from {}",
            packet.payload, to_sock_addr
        );
        let mut recv_buffer = [0u8; u16::MAX as usize];
        let Ok((length, origin)) = socket.recv_from(&mut recv_buffer) else {
            continue;
        };
        if origin != to_sock_addr {
            warn!(
                "(N)ACK: {}",
                WrongPeerAddr((to_sock_addr.ip(), origin.ip()))
            );
            continue;
        }
        let packet = Packet::from_bytes(&recv_buffer[0..length])?;
        match packet.payload {
            Payload::Ack => break,
            Payload::Nack => continue,
            _ => {
                warn!("received neither ACK nor NACK while waiting for acknowledgement");
                continue;
            }
        };
    }

    // TODO: sleep thread if sending to self to avoid race conditions between Tx and Rx

    Ok(())
}

pub fn build_packet_for_payload(payload: Payload) -> Result<Packet, DgetError> {
    // TODO: this match can be improved?
    //       we know that some subset of payload variants contain a ByteSerializable object

    let mut payload_buffer: Vec<u8> = vec![];
    match &payload {
        Payload::Ack => {}
        Payload::Nack => {}
        Payload::FileQueryRequest(file_query_request) => {
            payload_buffer.resize(file_query_request.size_in_bytes(), 0u8);
            file_query_request.to_bytes_buffer(&mut payload_buffer)?;
        }
        Payload::FileQueryResponseOk(file_query_response) => {
            payload_buffer.resize(file_query_response.size_in_bytes(), 0u8);
            file_query_response.to_bytes_buffer(&mut payload_buffer)?;
        }
        Payload::FileQueryResponseDeniedUnknown(query_id) => {
            payload_buffer.resize(query_id.size_in_bytes(), 0u8);
            query_id.to_bytes_buffer(&mut payload_buffer)?;
        }
        Payload::FileQueryResponseDeniedTooManyResults(query_id) => {
            payload_buffer.resize(query_id.size_in_bytes(), 0u8);
            query_id.to_bytes_buffer(&mut payload_buffer)?;
        }
        Payload::FileSenderRequest(file_sender_request) => {
            payload_buffer.resize(file_sender_request.size_in_bytes(), 0u8);
            file_sender_request.to_bytes_buffer(&mut payload_buffer)?;
        }
        Payload::FileSenderResponseOk(session_id) => {
            payload_buffer.resize(session_id.size_in_bytes(), 0u8);
            session_id.to_bytes_buffer(&mut payload_buffer)?;
        }
        Payload::FileSenderResponseDeniedUnknown(session_id) => {
            payload_buffer.resize(session_id.size_in_bytes(), 0u8);
            session_id.to_bytes_buffer(&mut payload_buffer)?;
        }
        Payload::FileSenderResponseDeniedUnknownFileId(session_id) => {
            payload_buffer.resize(session_id.size_in_bytes(), 0u8);
            session_id.to_bytes_buffer(&mut payload_buffer)?;
        }
        Payload::FileSenderResponseDeniedFileHashTreeTooBig(session_id) => {
            payload_buffer.resize(session_id.size_in_bytes(), 0u8);
            session_id.to_bytes_buffer(&mut payload_buffer)?;
        }
        Payload::FileReceiverRequest(file_receiver_request) => {
            payload_buffer.resize(file_receiver_request.size_in_bytes(), 0u8);
            file_receiver_request.to_bytes_buffer(&mut payload_buffer)?;
        }
        Payload::FileReceiverResponseOk(session_id) => {
            payload_buffer.resize(session_id.size_in_bytes(), 0u8);
            session_id.to_bytes_buffer(&mut payload_buffer)?;
        }
        Payload::FileReceiverResponseDeniedUnknown(session_id) => {
            payload_buffer.resize(session_id.size_in_bytes(), 0u8);
            session_id.to_bytes_buffer(&mut payload_buffer)?;
        }
        Payload::ChunkTransferRequest(chunk_transfer_request) => {
            payload_buffer.resize(chunk_transfer_request.size_in_bytes(), 0u8);
            chunk_transfer_request.to_bytes_buffer(&mut payload_buffer)?;
        }
        Payload::ChunkTransferResponseOk(chunk_transfer_response) => {
            payload_buffer.resize(chunk_transfer_response.size_in_bytes(), 0u8);
            chunk_transfer_response.to_bytes_buffer(&mut payload_buffer)?;
        }
        Payload::ChunkTransferResponseDeniedUnknown(session_id) => {
            payload_buffer.resize(session_id.size_in_bytes(), 0u8);
            session_id.to_bytes_buffer(&mut payload_buffer)?;
        }
    }
    let header = Header::for_payload(&payload, &payload_buffer);
    Ok(Packet { header, payload })
}
