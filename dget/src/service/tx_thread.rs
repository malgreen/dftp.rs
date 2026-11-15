use std::{
    fs::read_dir,
    net::{IpAddr, SocketAddr, UdpSocket},
    path::Path,
    sync::mpsc::{self},
    time::Duration,
};

use dftp::{header::Header, packet::Packet, payload::Payload, traits::ByteSerializable};
use notify::RecursiveMode;
use notify_debouncer_mini::new_debouncer;

use crate::{
    core::{paths::Paths, query::Query},
    error::DgetError,
};

pub struct TxThread;

impl TxThread {
    pub fn run() {
        // - listen for notify events
        // - match on the file event
        // - try to deserialize
        // - if it is waiting_to_send, send it and change waiting to send
        // - go next
        let Ok(paths) = Paths::new() else {
            println!("oops");
            return;
        };

        println!("checking dirs...");
        Self::on_query_dir_event(&paths.query_dir_path);

        let (tx, rx) = mpsc::channel();

        let mut debouncer = new_debouncer(Duration::from_millis(50), tx).expect("asd"); // TODO

        debouncer
            .watcher()
            .watch(paths.project_dirs.data_dir(), RecursiveMode::Recursive)
            .expect("msg"); // TODO

        println!("watching: {:?}", paths.project_dirs.data_dir());

        for result in rx {
            match result {
                Ok(events) => {
                    for event in events {
                        println!("{event:?}");
                        match event.path.parent() {
                            Some(parent) => match parent {
                                _ if parent == &paths.query_dir_path => {
                                    Self::on_query_file_event(&event.path)
                                }
                                _ => {}
                            },
                            None => {
                                println!("root?")
                            }
                        }
                    }
                }
                Err(_error) => todo!(),
            }
        }
    }

    fn on_query_dir_event(query_dir_path: &Path) {
        let Ok(files) = read_dir(query_dir_path) else {
            println!("oops");
            return;
        };

        for file in files {
            let Ok(file) = file else {
                println!("oops");
                continue;
            };

            Self::on_query_file_event(&file.path());
        }
    }

    fn on_query_file_event(query_file_path: &Path) {
        // TODO: consider returning Result<(), DgetError> and get caller to handle errors
        println!("checking query file: {query_file_path:?}");
        let mut query = match Query::from_file_path(query_file_path) {
            Ok(q) => q,
            Err(e) => {
                println!("Query Deserialization Error: {e:?}");
                return;
            }
        };

        if query.waiting_to_request {
            let payload = Payload::FileQueryRequest(query.request.clone());
            println!("sending FileQueryRequest to {}", query.peer_ip_address);
            if let Err(e) = send_payload_wait_for_ack(payload, &query.peer_ip_address) {
                println!("Query Request Error: {e:?}");
                return;
            }

            query.waiting_to_request = false;
            query.waiting_for_response = true;
            if let Err(e) = query.to_file() {
                println!("Query Serialization Error: {e:?}");
                return;
            }
        } else if query.waiting_to_respond {
            let response = match query.build_response() {
                Ok(r) => r,
                Err(e) => {
                    println!("Query Response Error: {e:?}");
                    return;
                }
            };

            let payload = Payload::FileQueryResponseOk(response.clone());
            println!("sending FileQueryResponse to {}", query.peer_ip_address);
            if let Err(e) = send_payload_wait_for_ack(payload, &query.peer_ip_address) {
                println!("Query Respond Error: {e:?}");
                return;
            }

            query.response = Some(response);
            query.waiting_to_respond = false;
            if let Err(e) = query.to_file() {
                println!("Query Serialization Error: {e:?}");
                return;
            }
        }
    }
}

fn send_payload_wait_for_ack(payload: Payload, to_ip_address: &IpAddr) -> Result<(), DgetError> {
    let packet = build_packet_for_payload(payload)?;

    let mut packet_buffer = vec![0u8; packet.size_in_bytes()];
    packet.to_bytes_buffer(&mut packet_buffer)?;

    let socket = UdpSocket::bind("0.0.0.0:0")?;
    let to_sock_addr = SocketAddr::new(*to_ip_address, 34254);
    let received_ack = false;
    // TODO: maybe have a timeout?
    while !received_ack {
        socket.send_to(&packet_buffer, to_sock_addr)?;
        let mut recv_buffer = [0u8; u16::MAX as usize];
        let (length, origin) = socket.recv_from(&mut recv_buffer)?;
        if origin != to_sock_addr {
            println!("received weird thing");
            continue;
        }
        println!("{}", String::from_utf8_lossy(&recv_buffer));
        let packet = Packet::from_bytes(&recv_buffer[0..length])?;
        match packet.payload {
            Payload::Ack => break,
            Payload::Nack => continue,
            _ => {
                println!("what")
            }
        };
    }

    Ok(())
}

fn build_packet_for_payload(payload: Payload) -> Result<Packet, DgetError> {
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
        Payload::FileQueryResponseDeniedUnknown => {}
        Payload::FileQueryResponseDeniedTooManyResults => {}
        Payload::FileSenderRequest(file_sender_request) => {
            payload_buffer.resize(file_sender_request.size_in_bytes(), 0u8);
            file_sender_request.to_bytes_buffer(&mut payload_buffer)?;
        }
        Payload::FileSenderResponseOk => {}
        Payload::FileSenderResponseDeniedUnknown => {}
        Payload::FileReceiverRequest(file_receiver_request) => {
            payload_buffer.resize(file_receiver_request.size_in_bytes(), 0u8);
            file_receiver_request.to_bytes_buffer(&mut payload_buffer)?;
        }
        Payload::FileReceiverResponseOk => {}
        Payload::FileReceiverResponseDeniedUnknown => {}
        Payload::ChunkTransferRequest(chunk_transfer_request) => {
            payload_buffer.resize(chunk_transfer_request.size_in_bytes(), 0u8);
            chunk_transfer_request.to_bytes_buffer(&mut payload_buffer)?;
        }
        Payload::ChunkTransferResponseOk(chunk_transfer_response) => {
            payload_buffer.resize(chunk_transfer_response.size_in_bytes(), 0u8);
            chunk_transfer_response.to_bytes_buffer(&mut payload_buffer)?;
        }
        Payload::ChunkTransferResponseDeniedUnknown => {}
    }
    let header = Header::for_payload(&payload, &payload_buffer);
    Ok(Packet { header, payload })
}
