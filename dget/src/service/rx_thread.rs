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
    },
    traits::ByteSerializable,
};

use crate::{core::query::Query, error::DgetError};

pub struct RxThread;

impl RxThread {
    pub fn run() -> Result<(), DgetError> {
        let udp_socket = UdpSocket::bind("127.0.0.1:34254")?;
        let mut udp_buffer = [0u8; u16::MAX as usize];
        loop {
            let (length, origin) = udp_socket.recv_from(&mut udp_buffer)?;
            println!(
                "UDP packet received -- length: {length} -- origin: {origin} -- content: {}",
                String::from_utf8_lossy(&udp_buffer)
            );

            // TODO: clean up some duplicate code
            let packet = match Packet::from_bytes(&udp_buffer[0..length]) {
                Ok(packet) => {
                    let ack_packet = Self::build_ack_or_nack_packet(false);
                    let mut ack_buffer = vec![0u8; ack_packet.size_in_bytes()];
                    ack_packet.to_bytes_buffer(&mut ack_buffer)?;
                    udp_socket.send_to(&ack_buffer, origin)?;
                    packet
                }
                Err(e) => {
                    let nack_packet = Self::build_ack_or_nack_packet(true);
                    let mut nack_buffer = vec![0u8; nack_packet.size_in_bytes()];
                    nack_packet.to_bytes_buffer(&mut nack_buffer)?;
                    udp_socket.send_to(&nack_buffer, origin)?;
                    println!("PACKET DESERIALIZATION ERROR : {e}");
                    continue;
                }
            };

            // HANDLE PAYLOAD, i.e. MATCH PAYLOAD CODE
            if origin.ip().is_loopback() {
                // NOTE: to avoid Tx/Rx race condition
                thread::sleep(Duration::from_secs(1));
            }
            println!("{}", packet.header.header_checksum);
            println!("{}", packet.header.payload_checksum);
            println!("{}", packet.header.payload_code);
            println!("{}", packet.header.payload_length);
            println!("|-> received {:?} from {}", packet.payload, origin);
            // TODO: let result = match {...} and handle error after
            match packet.payload {
                Payload::Ack => todo!(),
                Payload::Nack => todo!(),
                Payload::FileQueryRequest(file_query_request) => {
                    Self::recv_file_query_request(origin.ip(), &file_query_request);
                }
                Payload::FileQueryResponseOk(file_query_response) => {
                    Self::recv_file_query_response_ok(origin.ip(), &file_query_response);
                }
                Payload::FileQueryResponseDeniedUnknown => todo!(),
                Payload::FileQueryResponseDeniedTooManyResults => todo!(),
                Payload::FileSenderRequest(_file_sender_request) => todo!(),
                Payload::FileSenderResponseOk => todo!(),
                Payload::FileSenderResponseDeniedUnknown => todo!(),
                Payload::FileReceiverRequest(_file_receiver_request) => todo!(),
                Payload::FileReceiverResponseOk => todo!(),
                Payload::FileReceiverResponseDeniedUnknown => todo!(),
                Payload::ChunkTransferRequest(_chunk_transfer_request) => todo!(),
                Payload::ChunkTransferResponseOk(_chunk_transfer_response) => todo!(),
                Payload::ChunkTransferResponseDeniedUnknown => todo!(),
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

    fn recv_file_query_request(origin_ip_addr: IpAddr, request: &FileQueryRequest) {
        let query_file_path = match Query::get_file_path_from_query_id(&request.query_id) {
            Ok(p) => p,
            Err(e) => {
                println!("ERR: recv_file_query_request -- get_file_path_from_query_id: {e:?}");
                return;
            }
        };

        let existing_query = match Query::from_file_path(&query_file_path) {
            Ok(q) => Some(q),
            Err(e) => match e {
                DgetError::IoError(e) => match e.kind() {
                    std::io::ErrorKind::NotFound => None,
                    _ => {
                        println!(
                            "ERR: recv_file_query_request -- from_file_path -- I/O error: {e:?}"
                        );
                        return;
                    }
                },
                _ => {
                    println!("ERR: recv_file_query_request -- from_file_path: {e:?}");
                    return;
                }
            },
        };

        // let mut query = existing_query.unwrap_or_else(|| {
        //     Query::from_file_query_request(origin_ip_addr.to_string().as_str(), request)?
        // });

        let mut query = match existing_query {
            Some(q) => q,
            None => {
                let new_query =
                    Query::from_file_query_request(origin_ip_addr.to_string().as_str(), request);
                match new_query {
                    Ok(nq) => nq,
                    Err(e) => {
                        println!("ERR: recv_file_query_request -- from_file_query_request: {e:?}");
                        return;
                    }
                }
            }
        };

        query.waiting_to_request = false;
        query.waiting_to_respond = true;
        if let Err(e) = query.to_file() {
            println!("ERR: recv_file_query_request -- to_file: {e:?}");
            return;
        }
    }

    fn recv_file_query_response_ok(origin_ip_addr: IpAddr, response: &FileQueryResponse) {
        // TODO: don't unwrap
        println!("handle file query response ok from {origin_ip_addr}");
        let query_file_path = Query::get_file_path_from_query_id(&response.query_id).unwrap();
        let mut query = Query::from_file_path(&query_file_path).unwrap();
        query.response = Some(response.to_owned());
        query.waiting_for_response = false;
        query.to_file().unwrap();
    }
}
