use std::{
    net::{IpAddr, UdpSocket},
    thread,
    time::Duration,
};

use dftp::{
    header::Header,
    packet::Packet,
    payload::{
        Payload,
        file_query::{FileQueryRequest, FileQueryResponse},
        file_sender::FileSenderRequest,
    },
    traits::ByteSerializable,
};
use log::{error, info, warn};

use crate::{
    core::{query::Query, transfer::Transfer},
    error::DgetError::{self, WrongPeerAddr},
    traits::FileSerializable,
};

pub struct RxThread;

impl RxThread {
    pub fn run() {
        // NOTE: unwraps are used for unrecoverable errors
        let udp_socket = UdpSocket::bind("127.0.0.1:34254").unwrap();
        let mut udp_buffer = [0u8; u16::MAX as usize];
        loop {
            let (length, origin) = match udp_socket.recv_from(&mut udp_buffer) {
                Ok((l, o)) => (l, o),
                Err(e) => {
                    warn!("UDP error: {e}");
                    continue;
                }
            };
            info!("UDP packet received -- length: {length} -- origin: {origin} --",);

            // TODO: clean up some duplicate code
            let packet = match Packet::from_bytes(&udp_buffer[0..length]) {
                Ok(packet) => {
                    let ack_packet = Self::build_ack_or_nack_packet(false);
                    let mut ack_buffer = vec![0u8; ack_packet.size_in_bytes()];
                    if let Err(e) = ack_packet.to_bytes_buffer(&mut ack_buffer) {
                        warn!("could not serialize ACK for {origin} due to {e}");
                        continue;
                    };
                    if let Err(e) = udp_socket.send_to(&ack_buffer, origin) {
                        warn!("could not send ACK to {origin} due to {e}");
                        continue;
                    };
                    packet
                }
                Err(e) => {
                    error!("packet de-serialization error: {e} -- sending NACK to {origin}");
                    let nack_packet = Self::build_ack_or_nack_packet(true);
                    let mut nack_buffer = vec![0u8; nack_packet.size_in_bytes()];
                    if let Err(e) = nack_packet.to_bytes_buffer(&mut nack_buffer) {
                        warn!("could not serialize NACK for {origin} due to {e}");
                        continue;
                    };
                    if let Err(e) = udp_socket.send_to(&nack_buffer, origin) {
                        warn!("could not send NACK to {origin} due to {e}");
                        continue;
                    };
                    continue;
                }
            };

            // HANDLE PAYLOAD, i.e. MATCH PAYLOAD CODE
            if origin.ip().is_loopback() {
                // NOTE: to avoid Tx/Rx race condition
                thread::sleep(Duration::from_secs(1));
            }
            info!(
                "Packet parsed -- header checksum: {} -- payload checksum: {} -- payload code: {} -- payload length: {} --",
                packet.header.header_checksum,
                packet.header.payload_checksum,
                packet.header.payload_code,
                packet.header.payload_length
            );
            info!(
                "Handling payload of type '{:?}' from '{}' ",
                packet.payload, origin
            );
            let result = match packet.payload {
                // acknowledgements
                Payload::Ack => todo!(),
                Payload::Nack => todo!(),
                // query
                Payload::FileQueryRequest(file_query_request) => {
                    Self::recv_file_query_request(origin.ip(), &file_query_request)
                }
                Payload::FileQueryResponseOk(file_query_response) => {
                    Self::recv_file_query_response_ok(origin.ip(), &file_query_response)
                }
                Payload::FileQueryResponseDeniedUnknown => todo!(),
                Payload::FileQueryResponseDeniedTooManyResults => todo!(),
                // file sender
                Payload::FileSenderRequest(file_sender_request) => {
                    Self::recv_file_sender_request(origin.ip(), &file_sender_request)
                }
                Payload::FileSenderResponseOk => todo!(),
                Payload::FileSenderResponseDeniedUnknown => todo!(),
                // file receiver
                Payload::FileReceiverRequest(_file_receiver_request) => todo!(),
                Payload::FileReceiverResponseOk => todo!(),
                Payload::FileReceiverResponseDeniedUnknown => todo!(),
                // chunk transfer
                Payload::ChunkTransferRequest(_chunk_transfer_request) => todo!(),
                Payload::ChunkTransferResponseOk(_chunk_transfer_response) => todo!(),
                Payload::ChunkTransferResponseDeniedUnknown => todo!(),
            };

            if let Err(e) = result {
                error!("{e}");
            }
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

    fn recv_file_query_request(
        origin_ip_addr: IpAddr,
        request: &FileQueryRequest,
    ) -> Result<(), DgetError> {
        let query_file_path = Query::get_file_path_from_query_id(&request.query_id)?;

        let existing_query = match Query::from_file_path(&query_file_path) {
            Ok(q) => Some(q),
            Err(e) => match e {
                DgetError::IoError(e) => match e.kind() {
                    std::io::ErrorKind::NotFound => None,
                    _ => return Err(e.into()),
                },
                _ => return Err(e),
            },
        };

        let mut query = match existing_query {
            Some(q) => q,
            None => Query::from_file_query_request(&origin_ip_addr, request),
        };

        query.waiting_to_request = false;
        query.waiting_to_respond = true;
        query.to_file()?;

        Ok(())
    }

    fn recv_file_query_response_ok(
        origin_ip_addr: IpAddr,
        response: &FileQueryResponse,
    ) -> Result<(), DgetError> {
        let query_file_path = Query::get_file_path_from_query_id(&response.query_id)?;
        let mut query = Query::from_file_path(&query_file_path)?;
        if origin_ip_addr != query.peer_ip_address {
            return Err(WrongPeerAddr((query.peer_ip_address, origin_ip_addr)));
        }
        query.response = Some(response.to_owned());
        query.waiting_for_response = false;
        query.to_file()?;

        Ok(())
    }

    fn recv_file_sender_request(
        from_ip_addr: IpAddr,
        request: &FileSenderRequest,
    ) -> Result<(), DgetError> {
        let transfer_file_path = Transfer::get_file_path_from_session_id(&request.session_id)?;

        let existing_transfer = match Transfer::from_file_path(&transfer_file_path) {
            Ok(t) => Some(t),
            Err(e) => match e {
                DgetError::IoError(e) => match e.kind() {
                    std::io::ErrorKind::NotFound => None,
                    _ => return Err(e.into()),
                },
                _ => return Err(e),
            },
        };

        let mut transfer = match existing_transfer {
            Some(t) => t,
            None => Transfer::from_file_sender_request(request),
        };

        info!("setting initator_addr to {from_ip_addr}");
        transfer.initiator_addr = Some(from_ip_addr);
        transfer.am_sender = true;
        transfer.to_file()?;

        Ok(())
    }
}
