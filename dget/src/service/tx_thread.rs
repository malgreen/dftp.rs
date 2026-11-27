use std::{
    collections::{HashMap, HashSet},
    fs::{self, OpenOptions, read_dir, remove_dir_all},
    io::{Read, Write},
    net::{IpAddr, SocketAddr, UdpSocket},
    path::{Path, PathBuf},
    sync::mpsc::{self},
    time::Duration,
};

use dftp::{
    constants::{MAX_FILE_HASH_TREE_HEIGHT, MAX_FILE_HASH_TREE_SIZE},
    file::{
        file_chunk::build_file_chunks,
        file_hash_tree::{build_file_hash_tree, compare_file_hash_trees},
        file_id::build_file_id,
    },
    header::Header,
    packet::Packet,
    payload::{
        Payload,
        chunk_transfer::{ChunkTransferRequest, ChunkTransferResponse},
    },
    traits::ByteSerializable,
};
use log::{debug, error, info, warn};
use notify::RecursiveMode;
use notify_debouncer_full::new_debouncer;

use crate::{
    core::{paths::Paths, query::Query, register::Register, transfer::Transfer},
    error::{
        DgetError::{self, TransferError, WrongPeerAddr},
        TransferErrorKind,
    },
    traits::FileSerializable,
};

pub struct TxThread;

impl TxThread {
    pub fn run() {
        // NOTE: expects are used for unrecoverable errors
        let paths = Paths::new().expect("should be able to get project paths");

        Self::check_data_dir(&paths);

        let (tx, rx) = mpsc::channel();

        let mut debouncer = new_debouncer(Duration::from_millis(500), None, tx)
            .expect("should be able to create a new notify debouncer");

        debouncer
            .watch(paths.project_dirs.data_dir(), RecursiveMode::Recursive)
            .expect("should be able to watch the data directory");

        info!("watching: {:?}", paths.project_dirs.data_dir());
        for notify_result in rx {
            match notify_result {
                Ok(events) => {
                    for event in events {
                        let Some(event_path) = event.paths.last() else {
                            warn!("No paths for event: {event:?}");
                            continue;
                        };
                        debug!("handling event for path: '{:?}'", event_path);
                        let Some(event_path_parent) = event_path.parent() else {
                            warn!("path: '{:?}' has no parent", event_path);
                            continue;
                        };
                        let result = match event_path_parent {
                            _ if event_path_parent == &paths.query_dir_path => {
                                Self::on_query_file_event(&event_path)
                            }
                            _ if event_path_parent == &paths.transfer_dir_path => {
                                Self::on_transfer_file_event(&event_path)
                            }
                            _ if let Some(parent_parent) = event_path_parent.parent()
                                && parent_parent == &paths.chunks_dir_path =>
                            {
                                Self::on_chunk_dir_event(event_path_parent)
                            }
                            _ => {
                                continue;
                            }
                        };
                        if let Err(e) = result {
                            error!("TxThread error: {e}")
                        }
                    }
                }
                Err(e) => {
                    error!("TxThread notify error: {e:?}");
                    continue;
                }
            };
        }
    }

    fn on_query_dir_event(query_dir_path: &Path) -> Result<(), DgetError> {
        let files = read_dir(query_dir_path)?;

        for file in files {
            let file = match file {
                Ok(f) => f,
                Err(e) => {
                    error!("ReadDir file error: {e}");
                    continue;
                }
            };

            if let Err(e) = Self::on_query_file_event(&file.path()) {
                error!("query file event error: {e}");
                continue;
            }
        }

        Ok(())
    }

    fn on_query_file_event(query_file_path: &Path) -> Result<(), DgetError> {
        info!("handling event for query file: '{query_file_path:?}'");
        let mut query = Query::from_file_path(query_file_path)?;

        if query.waiting_to_request {
            let packet =
                build_packet_for_payload(Payload::FileQueryRequest(query.request.clone()))?;
            info!("sending FileQueryRequest to {}", query.peer_ip_address);
            send_packet_wait_for_ack(&packet, &query.peer_ip_address)?;
            info!("FileQueryRequest to {} sent", query.peer_ip_address);

            query.waiting_to_request = false;
            query.waiting_for_response = true;
            query.to_file()?;
        }

        if query.waiting_to_respond {
            let response = query.build_response()?;
            let packet = build_packet_for_payload(Payload::FileQueryResponseOk(response.clone()))?;
            info!("sending FileQueryResponse to {}", query.peer_ip_address);
            send_packet_wait_for_ack(&packet, &query.peer_ip_address)?;
            info!("FileQueryResponse to {} sent", query.peer_ip_address);

            query.response = Some(response);
            query.waiting_to_respond = false;
            query.to_file()?;
        }

        Ok(())
    }

    fn on_transfer_file_event(transfer_file_path: &Path) -> Result<(), DgetError> {
        info!("handling event for transfer file: '{transfer_file_path:?}'");
        let mut transfer = Transfer::from_file_path(transfer_file_path)?;
        if transfer.done {
            return Ok(());
        }

        if transfer.am_initiator {
            if transfer.senders_requested != transfer.senders
                && let Some(request) = &transfer.file_sender_request
            {
                // i.e. if the senders requested is different to the actual senders
                transfer.senders_requested = HashSet::new();
                for &sender in &transfer.senders {
                    let mut request = request.clone();
                    let Some(sender_index) = get_addr_index_from_u128s(&sender, &request.senders)
                    else {
                        return Err(DgetError::TransferError(
                            TransferErrorKind::AddrIsNotASender(sender),
                        ));
                    };
                    request.sender_id = sender_index as u8; // TODO: unchecked
                    let payload = Payload::FileSenderRequest(request);
                    let packet = build_packet_for_payload(payload)?;
                    info!("sending FileSenderRequest to {}", sender);
                    send_packet_wait_for_ack(&packet, &sender)?;
                    transfer.senders_requested.insert(sender);
                }
                transfer.to_file()?;
            }
        }
        if transfer.am_sender {
            if transfer.send_file_sender_response {
                let Some(initiator_addr) = transfer.initiator_addr else {
                    return Err(TransferError(TransferErrorKind::MissingInitiatorAddress));
                };

                let mut payload =
                    Payload::FileSenderResponseDeniedUnknownFileId(transfer.session_id);
                let mut found_file_path: Option<PathBuf> = None;

                for file_path in Register::from_register_file_path()?.files {
                    let Some(file_name_str) = file_path.file_name().unwrap_or_default().to_str()
                    else {
                        warn!("{:?} contains invalid unicode", file_path.file_name());
                        continue;
                    };
                    // TODO: the register should probably be a map of file ids to files
                    // this is way too inefficient
                    let mut file = OpenOptions::new()
                        .read(true)
                        .write(false)
                        .create(false)
                        .open(&file_path)?;

                    let mut file_bytes = vec![];
                    let &file_length = &file.read_to_end(&mut file_bytes)?;

                    let file_id = build_file_id(file_name_str, &file_bytes[..file_length]);
                    info!("id for {file_name_str}: {}", const_hex::encode(file_id));
                    if file_id != transfer.file_id {
                        continue;
                    }
                    let file_hash_tree = build_file_hash_tree(
                        &build_file_chunks(&file_bytes[..file_length], transfer.chunk_size),
                        MAX_FILE_HASH_TREE_HEIGHT,
                    )?;
                    if file_hash_tree.len() > MAX_FILE_HASH_TREE_SIZE {
                        payload = Payload::FileSenderResponseDeniedFileHashTreeTooBig(
                            transfer.session_id,
                        );
                    } else {
                        payload = Payload::FileSenderResponseOk(transfer.session_id);
                    }
                    found_file_path = Some(file_path);
                    break;
                }

                info!("sending {payload:?} to {initiator_addr}");
                let ok = match payload {
                    Payload::FileSenderResponseOk(_) => true,
                    _ => false,
                };
                let packet = build_packet_for_payload(payload)?;
                send_packet_wait_for_ack(&packet, &initiator_addr)?;
                transfer.send_file_sender_response = false;
                if ok {
                    transfer.sender_file_path = found_file_path;
                    transfer.send_file_receiver_requests = true; // TODO
                    transfer.file_receiver_request = Some(transfer.build_file_receiver_request()?);
                };
                transfer.to_file()?;
            }

            if transfer.outgoing_chunk_indices.iter().count() > 0
                && let Some(file_path) = &transfer.sender_file_path
            {
                // i.e. should send file chunks
                let mut file = OpenOptions::new()
                    .read(true)
                    .write(false)
                    .create(false)
                    .open(&file_path)?;

                let mut file_buffer = vec![];

                file.lock()?;
                file.read_to_end(&mut file_buffer)?;
                file.unlock()?;
                let file_chunks = build_file_chunks(&file_buffer, transfer.chunk_size);
                // TODO: optimization?
                for (addr, indices) in transfer.outgoing_chunk_indices {
                    info!("sending indices to {addr}");
                    for index in indices {
                        let Some(chunk_data) = file_chunks.get(index as usize) else {
                            // TODO: usize->u64 unchecked cast
                            return Err(DgetError::TransferError(TransferErrorKind::FileNameEmpty));
                        };
                        let response =
                            ChunkTransferResponse::new(transfer.session_id, index, chunk_data)?;
                        let payload = Payload::ChunkTransferResponseOk(response);
                        let packet = build_packet_for_payload(payload)?;
                        info!("sending index {index} to {addr}");
                        send_packet_wait_for_ack(&packet, &addr)?;
                    }
                }
                transfer.outgoing_chunk_indices = HashMap::new();
                transfer.to_file()?;
            }

            if transfer.send_file_receiver_requests
                && let Some(file_receiver_request) = &transfer.file_receiver_request
                && transfer.receivers_requested != transfer.receivers
            {
                // i.e. if receivers need to be sent a request (either new or to update)
                transfer.receivers_requested = HashSet::new();
                for &receiver in &transfer.receivers {
                    let mut request = file_receiver_request.clone();
                    let Some(receiver_index) =
                        get_addr_index_from_u128s(&receiver, &request.receivers)
                    else {
                        return Err(DgetError::TransferError(
                            TransferErrorKind::AddrIsNotAReceiver(receiver),
                        ));
                    };
                    request.receiver_id = receiver_index as u8; // TODO: unchecked
                    let payload = Payload::FileReceiverRequest(request);
                    let packet = build_packet_for_payload(payload)?;
                    info!("sending FileReceiverRequest to {receiver}");
                    send_packet_wait_for_ack(&packet, &receiver)?;
                    info!("sent FileReceiverRequest to {receiver}");
                    transfer.receivers_requested.insert(receiver);
                }
                transfer.to_file()?;
            }
        }

        if transfer.am_receiver {
            if transfer.downloaded_chunk_indices == transfer.total_chunk_indices
                && let Some(receiver_request) = &transfer.file_receiver_request
            {
                let mut local_file_chunks: Vec<Box<[u8]>> = vec![];
                let mut local_file_indices: Vec<u64> = transfer
                    .downloaded_chunk_indices
                    .iter()
                    .map(|u| *u)
                    .collect();
                local_file_indices.sort();

                for (_, &index) in local_file_indices.iter().enumerate() {
                    let file_path = transfer.get_chunk_file_path(index)?; // FIXME: this means a new Paths object is constructed for every chunk
                    let mut file = OpenOptions::new()
                        .read(true)
                        .write(false)
                        .create(false)
                        .open(file_path)?;
                    let mut file_buffer = vec![];
                    file.lock()?;
                    file.read_to_end(&mut file_buffer)?;
                    file.unlock()?;

                    local_file_chunks.push(file_buffer.into_boxed_slice());
                }
                // compare against file hash tree from transfer
                let local_file_hash_tree =
                    build_file_hash_tree(&local_file_chunks, MAX_FILE_HASH_TREE_HEIGHT)?;

                let wrong_indices = compare_file_hash_trees(
                    &receiver_request.file_hash_tree,
                    &local_file_hash_tree,
                    transfer.total_chunk_indices.len(),
                )?;

                if wrong_indices.len() < 1 {
                    // if correct:   write file buffer to a new file
                    let mut local_file_buffer: Vec<u8> = vec![];
                    for chunk in local_file_chunks {
                        local_file_buffer.append(&mut chunk.into_vec());
                    }
                    local_file_buffer.truncate(receiver_request.file_size as usize); // TODO: unchecked

                    let paths = Paths::new()?;
                    let download_dir = paths.downloads_dir;
                    let local_file_path =
                        download_dir.join(String::from(receiver_request.file_name.clone()));
                    let mut local_file = OpenOptions::new()
                        .read(true)
                        .write(true)
                        .create(true)
                        .open(&local_file_path)?;
                    info!(
                        "transfer complete... saving as '{local_file_path:?}', cleaning chunks, and adding file to register"
                    );
                    local_file.lock()?;
                    local_file.write_all(&local_file_buffer)?;
                    local_file.unlock()?;

                    transfer.done = true;
                    transfer.downloaded_chunk_indices = HashSet::new();
                    transfer.to_file()?;

                    remove_dir_all(transfer.get_chunk_dir_path()?)?;

                    Register::add_path_to_register(&local_file_path)?;
                    return Ok(());
                } else {
                    // if incorrect: remove downloaded chunks from incorrect branches

                    for index in wrong_indices {
                        let index_u64 = index as u64; // TODO: unchecked
                        transfer.downloaded_chunk_indices.remove(&index_u64);
                        transfer.requested_chunk_indices.remove(&index_u64); // to re-request
                    }
                    transfer.to_file()?;
                }
            }

            if transfer.senders_not_responded.len() > 0 {
                // what should a receiver check? if there is enough disk space?
                let payload = Payload::FileReceiverResponseOk(transfer.session_id);
                let packet = build_packet_for_payload(payload)?;
                let mut senders_responded_to: HashSet<IpAddr> = HashSet::new();
                for sender in &transfer.senders_not_responded {
                    info!("sending FileReceiverResponseOk to {sender}");
                    send_packet_wait_for_ack(&packet, &sender)?;
                    senders_responded_to.insert(*sender);
                }
                for sender in senders_responded_to {
                    transfer.senders_not_responded.remove(&sender);
                    transfer.valid_senders.insert(sender);
                }

                transfer.to_file()?;
            }

            if transfer.requested_chunk_indices != transfer.total_chunk_indices
                && transfer.valid_senders == transfer.senders
            {
                // i.e. if chunks need to be requested
                // TODO: there is a more efficient way to do this check, I am guessing

                // 1. send chunk requests to the senders
                //      the sender distribution is computed by filtering the indices
                let indices_to_request_from_senders = transfer
                    .responsible_chunk_indices
                    .difference(&transfer.requested_chunk_indices)
                    .map(|i| i.to_owned())
                    .collect::<HashSet<u64>>();
                let senders_count = transfer.senders.iter().count() as u64; // TODO: unchecked
                for (i, sender) in transfer.senders.iter().enumerate() {
                    let sender_indices: Vec<u64> = indices_to_request_from_senders
                        .iter()
                        .filter(|&j| (j + i as u64) % senders_count == 0) // TODO: unchecked
                        .map(|j| j.to_owned())
                        .collect();
                    if sender_indices.len() < 1 {
                        info!("skipping ChunkTransferRequest to {sender} with 0 indices");
                        continue;
                    }
                    let request = ChunkTransferRequest::new(transfer.session_id, &sender_indices)?;
                    let payload = Payload::ChunkTransferRequest(request);
                    let packet = build_packet_for_payload(payload)?;
                    send_packet_wait_for_ack(&packet, sender)?;
                    for chunk_index in sender_indices {
                        transfer.requested_chunk_indices.insert(chunk_index);
                    }
                }

                // 2. construct chunk requests to other receivers
                //      the receiver distribution is computed
                //      in order to find out which receivers
                //      are responsible for which chunk indices
                let indices_to_request_from_receivers = transfer
                    .total_chunk_indices
                    .difference(&transfer.responsible_chunk_indices)
                    .to_owned()
                    .map(|i| i.to_owned())
                    .to_owned()
                    .collect::<HashSet<u64>>()
                    .difference(&transfer.requested_chunk_indices)
                    .map(|i| i.to_owned())
                    .collect::<HashSet<u64>>();

                let receivers_count = transfer.receivers.iter().count() as u64; // TODO: unchecked
                for (i, receiver) in transfer.receivers.iter().enumerate() {
                    let receiver_indices: Vec<u64> = indices_to_request_from_receivers
                        .iter()
                        .filter(|&j| (j + i as u64) % receivers_count == 0) // TODO: unchecked
                        .map(|j| j.to_owned())
                        .collect();
                    if receiver_indices.len() < 1 {
                        info!("skipping ChunkTransferRequest to {receiver} with 0 indices");
                        continue;
                    }
                    let request =
                        ChunkTransferRequest::new(transfer.session_id, &receiver_indices)?;
                    let payload = Payload::ChunkTransferRequest(request);
                    let packet = build_packet_for_payload(payload)?;
                    send_packet_wait_for_ack(&packet, receiver)?;
                    for chunk_index in receiver_indices {
                        transfer.requested_chunk_indices.insert(chunk_index);
                    }
                }

                transfer.to_file()?;
            }
        }
        Ok(())
    }

    fn on_chunk_dir_event(chunk_dir_path: &Path) -> Result<(), DgetError> {
        let Some(dir_name_os_str) = chunk_dir_path.file_name() else {
            return Err(DgetError::TransferError(
                TransferErrorKind::ChunkDirectoryPathDoesNotContainName,
            ));
        };
        let Some(dir_name_str) = dir_name_os_str.to_str() else {
            return Err(DgetError::TransferError(
                TransferErrorKind::ChunkDirectoryPathDoesContainsInvalidUnicode,
            ));
        };
        let session_id = const_hex::decode(&dir_name_str)?;
        let Ok(session_id): Result<[u8; 32], _> = session_id.try_into() else {
            return Err(DgetError::TransferError(
                TransferErrorKind::ChunkDirectoryPathIsInvalidSessionId(
                    chunk_dir_path.to_path_buf(),
                ),
            ));
        };
        let mut transfer = Transfer::from_session_id(session_id)?;
        for file in fs::read_dir(chunk_dir_path)? {
            let Ok(file) = file else {
                warn!("invalid file: '{file:?}'");
                continue;
            };
            let file_path = file.path();
            let file_stem_string = file_path
                .file_stem()
                .unwrap_or_default()
                .to_str()
                .unwrap_or("<invalid file name>"); // TODO: should be fine?
            let Ok(file_stem_u64) = u64::from_str_radix(&file_stem_string, 10) else {
                warn!("file: '{file_path:?}' cannot be decoded to u64");
                continue;
            };
            if !transfer.total_chunk_indices.contains(&file_stem_u64) {
                warn!("chunk index: '{file_stem_u64:?}' is not in 'total_chunk_indices'");
                continue;
            }
            transfer.downloaded_chunk_indices.insert(file_stem_u64);
        }
        transfer.to_file()?;
        Ok(())
    }

    fn check_data_dir(paths: &Paths) {
        info!("checking: {:?}", paths.project_dirs.data_dir());
        if let Err(e) = Self::on_query_dir_event(&paths.query_dir_path) {
            error!("Query Directory event error: {e}");
        }
        for file in
            read_dir(&paths.transfer_dir_path).expect("should be able to read transfer directory")
        {
            let file = match file {
                Ok(f) => f,
                Err(e) => {
                    error!("cannot read file in transfer directory: {e}");
                    continue;
                }
            };
            if let Err(e) = Self::on_transfer_file_event(&file.path()) {
                error!("on_transfer_file_event error: {e}");
                continue;
            }
            let transfer = match Transfer::from_file_path(&file.path()) {
                Ok(t) => t,
                Err(e) => {
                    error!("file is not transfer: {e}");
                    continue;
                }
            };
            let chunk_dir_path = match transfer.get_chunk_dir_path() {
                Ok(d) => d,
                Err(e) => {
                    error!("transfer.get_chunk_dir_path: {e}");
                    continue;
                }
            };
            if let Err(e) = Self::on_chunk_dir_event(&chunk_dir_path) {
                error!("on_chunk_dir_event error: {e}");
                continue;
            }
        }
    }
}

fn send_packet_wait_for_ack(packet: &Packet, to_ip_address: &IpAddr) -> Result<(), DgetError> {
    let mut packet_buffer = vec![0u8; packet.size_in_bytes()];
    packet.to_bytes_buffer(&mut packet_buffer)?;
    packet_buffer.shrink_to_fit();

    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.set_read_timeout(Some(Duration::from_secs(5)))?;
    let to_sock_addr = SocketAddr::new(*to_ip_address, 34254);
    let received_ack = false;
    while !received_ack {
        socket.send_to(&packet_buffer, to_sock_addr)?;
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

fn get_addr_index_from_u128s(addr: &IpAddr, boxed_slice: &[u128]) -> Option<usize> {
    let addr_bytes = match addr {
        IpAddr::V4(ipv4_addr) => ipv4_addr.to_ipv6_mapped().octets(),
        IpAddr::V6(ipv6_addr) => ipv6_addr.octets(),
    };
    let addr_as_u128 = u128::from_le_bytes(addr_bytes);
    boxed_slice.iter().position(|&a| a == addr_as_u128)
}
