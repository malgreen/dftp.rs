use std::{
    collections::HashSet,
    fs::OpenOptions,
    io::Write,
    net::{IpAddr, UdpSocket},
    thread,
    time::Duration,
};

use dftp::{
    file::file_chunk::get_chunk_amount,
    header::Header,
    packet::Packet,
    payload::{
        Payload,
        chunk_transfer::{ChunkTransferRequest, ChunkTransferResponse},
        file_query::{FileQueryRequest, FileQueryResponse},
        file_receiver::FileReceiverRequest,
        file_sender::FileSenderRequest,
    },
    session::session_id::SessionId,
    traits::ByteSerializable,
};
use log::{error, info, warn};

use crate::{
    core::{query::Query, transfer::Transfer},
    error::{
        DgetError::{self, WrongPeerAddr},
        TransferErrorKind,
    },
    traits::FileSerializable,
};

pub struct RxThread;

impl RxThread {
    pub fn run() {
        // NOTE: unwraps are used for unrecoverable errors
        // TODO: use .expect instead
        let udp_socket = UdpSocket::bind("0.0.0.0:34254").unwrap();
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
                    let ack_packet = Self::build_ack_or_nack_packet(true);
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
                    let nack_packet = Self::build_ack_or_nack_packet(false);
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
                Payload::FileQueryResponseDeniedUnknown(_query_id) => todo!(),
                Payload::FileQueryResponseDeniedTooManyResults(_query_id) => todo!(),
                // file sender
                Payload::FileSenderRequest(file_sender_request) => {
                    Self::recv_file_sender_request(origin.ip(), &file_sender_request)
                }
                Payload::FileSenderResponseOk(session_id) => {
                    Self::recv_file_sender_response(origin.ip(), session_id, true)
                }
                Payload::FileSenderResponseDeniedUnknown(session_id) => {
                    Self::recv_file_sender_response(origin.ip(), session_id, false)
                }
                Payload::FileSenderResponseDeniedUnknownFileId(session_id) => {
                    Self::recv_file_sender_response(origin.ip(), session_id, false)
                }
                Payload::FileSenderResponseDeniedFileHashTreeTooBig(session_id) => {
                    Self::recv_file_sender_response(origin.ip(), session_id, false)
                }
                // file receiver
                Payload::FileReceiverRequest(file_receiver_request) => {
                    Self::recv_file_receiver_request(origin.ip(), &file_receiver_request)
                }
                Payload::FileReceiverResponseOk(session_id) => {
                    Self::recv_file_receiver_response(origin.ip(), session_id, true)
                }
                Payload::FileReceiverResponseDeniedUnknown(_session_id) => todo!(),
                // chunk transfer
                Payload::ChunkTransferRequest(chunk_transfer_request) => {
                    Self::recv_chunk_transfer_request(origin.ip(), chunk_transfer_request)
                }
                Payload::ChunkTransferResponseOk(chunk_transfer_response) => {
                    Self::recv_chunk_transfer_response_ok(origin.ip(), chunk_transfer_response)
                }
                Payload::ChunkTransferResponseDeniedUnknown(_session_id) => todo!(),
            };

            if let Err(e) = result {
                error!("{e}");
            }
        }
    }

    fn build_ack_or_nack_packet(positive: bool) -> Packet {
        let payload = if positive {
            Payload::Ack
        } else {
            Payload::Nack
        };
        let payload_buffer = [];

        let header = Header::for_payload(&payload, &payload_buffer);

        Packet { header, payload }
    }

    fn recv_file_query_request(
        from_addr: IpAddr,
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
            None => Query::from_file_query_request(&from_addr, request),
        };

        query.waiting_to_request = false;
        query.waiting_to_respond = true;
        query.to_file()?;

        Ok(())
    }

    fn recv_file_query_response_ok(
        from_addr: IpAddr,
        response: &FileQueryResponse,
    ) -> Result<(), DgetError> {
        let query_file_path = Query::get_file_path_from_query_id(&response.query_id)?;
        let mut query = Query::from_file_path(&query_file_path)?;
        if from_addr != query.peer_ip_address {
            return Err(WrongPeerAddr((query.peer_ip_address, from_addr)));
        }
        query.response = Some(response.to_owned());
        query.waiting_for_response = false;
        query.to_file()?;

        Ok(())
    }

    fn recv_file_sender_request(
        from_addr: IpAddr,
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
            Some(mut t) => {
                t.update_from_file_sender_request(request);
                t
            }
            None => Transfer::from_file_sender_request(request),
        };

        info!("setting initator_addr to {from_addr}");
        transfer.initiator_addr = Some(from_addr);
        transfer.am_sender = true;
        transfer.waiting_to_send_file_sender_response = true;
        transfer.to_file()?;

        Ok(())
    }

    fn recv_file_sender_response(
        from_addr: IpAddr,
        session_id: SessionId,
        positive: bool,
    ) -> Result<(), DgetError> {
        let mut transfer = Transfer::from_session_id(session_id)?;
        // transfer.sender_responses.insert(from_addr, positive);
        if !positive {
            transfer.senders.remove(&from_addr);
            transfer.senders_requested.remove(&from_addr);
        }
        transfer.to_file()?;

        Ok(())
    }

    fn recv_file_receiver_request(
        from_addr: IpAddr,
        request: &FileReceiverRequest,
    ) -> Result<(), DgetError> {
        let transfer_file_path = Transfer::get_file_path_from_session_id(&request.session_id)?;

        // TODO: can probably be put into a function?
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
            Some(mut t) => {
                t.update_from_file_receiver_request(request);
                t
            }
            None => Transfer::from_file_receiver_request(request),
        };

        let Some(receiver_id) = transfer.receiver_id else {
            return Err(DgetError::TransferError(
                TransferErrorKind::TransferMissingReceiverId,
            ));
        };

        transfer.am_receiver = true;
        transfer.senders_need_response.insert(from_addr);
        let mut chunk_indices = HashSet::<u64>::new();
        for i in 0..get_chunk_amount(request.file_size, request.chunk_size) {
            chunk_indices.insert(i);
        }
        transfer.total_chunk_indices = chunk_indices;
        transfer.responsible_chunk_indices = transfer
            .total_chunk_indices
            .iter()
            .filter(|&j| (j + receiver_id as u64) % transfer.senders.iter().count() as u64 == 0) // TODO: unchecked
            .map(|j| j.to_owned())
            .collect();
        transfer.to_file()?;

        Ok(())
    }

    fn recv_file_receiver_response(
        from_addr: IpAddr,
        session_id: SessionId,
        positive: bool,
    ) -> Result<(), DgetError> {
        let mut transfer = Transfer::from_session_id(session_id)?;
        // transfer.receiver_responses.insert(from_addr, positive);
        if !positive {
            transfer.receivers.remove(&from_addr);
        }
        // transfer.
        transfer.to_file()?;

        Ok(())
    }

    fn recv_chunk_transfer_request(
        from_addr: IpAddr,
        request: ChunkTransferRequest,
    ) -> Result<(), DgetError> {
        let mut transfer = Transfer::from_session_id(request.session_id)?;
        let mut chunk_indices_to_send = HashSet::new();
        for r in request.chunk_indices {
            chunk_indices_to_send.insert(r);
        }
        transfer
            .chunk_indices_to_send
            .insert(from_addr, chunk_indices_to_send);

        transfer.to_file()?;

        Ok(())
    }

    fn recv_chunk_transfer_response_ok(
        _: IpAddr,
        response: ChunkTransferResponse,
    ) -> Result<(), DgetError> {
        let transfer = Transfer::from_session_id(response.session_id)?;

        let chunk_file_path = transfer.get_chunk_file_path(response.chunk_index)?;

        let mut chunk_file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(&chunk_file_path)?;

        chunk_file.lock()?;
        chunk_file.set_len(0)?;
        chunk_file.write_all(&response.chunk_data)?;
        chunk_file.unlock()?;

        Ok(())
    }
}
