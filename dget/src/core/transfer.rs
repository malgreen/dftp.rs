use std::{
    collections::{HashMap, HashSet},
    fs::{self, OpenOptions},
    io::{Read, Write},
    net::IpAddr,
    path::PathBuf,
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use dftp::{
    constants::{
        MAX_CHUNK_INDICES_PER_REQUEST, MAX_FILE_HASH_TREE_HEIGHT, MAX_FILE_HASH_TREE_SIZE,
    },
    file::{
        file_chunk::{build_file_chunks, get_chunk_amount},
        file_hash_tree::{build_file_hash_tree, compare_file_hash_trees},
        file_id::{FileId, build_file_id},
    },
    payload::{
        Payload,
        chunk_transfer::{ChunkTransferRequest, ChunkTransferResponse},
        file_receiver::FileReceiverRequest,
        file_sender::FileSenderRequest,
    },
    session::session_id::{SessionId, build_session_id},
};
use log::{debug, info, warn};
use serde::{Deserialize, Serialize};

use crate::{
    core::{build_packet_for_payload, paths::Paths, register::Register, send_packet_wait_for_ack},
    error::{
        DgetError::{self, TransferError},
        TransferErrorKind,
    },
    traits::FileSerializable,
};

#[derive(Serialize, Deserialize)]
pub struct Transfer {
    // general
    pub session_id: SessionId,
    pub file_id: FileId,
    pub senders: HashSet<IpAddr>,
    pub receivers: HashSet<IpAddr>,
    pub chunk_size: u16,
    pub done: bool,
    pub local_file_path: Option<PathBuf>, // used when creating, finalizing, sending chunks

    // initator-specific
    pub am_initiator: bool, // set to true if constructing a new transfer
    pub senders_requested: HashSet<IpAddr>,

    // sender-specific
    pub am_sender: bool,       // set to true if a FileSenderRequest is received
    pub sender_id: Option<u8>, // only used when acting as a sender
    pub initiator_addr: Option<IpAddr>, // used to respond to FileSenderRequests
    pub send_file_sender_response: bool,
    pub send_file_receiver_requests: bool,
    pub receivers_requested: HashSet<IpAddr>,
    pub outgoing_chunk_indices: HashMap<IpAddr, HashSet<u64>>,

    // receiver-specific
    pub am_receiver: bool, // set to true if a FileReceiverRequest is received
    pub receiver_id: Option<u8>, // only used when acting as a receiver
    pub senders_not_responded_to: HashSet<IpAddr>,
    pub valid_senders: HashSet<IpAddr>,

    // requests
    pub file_sender_request: Option<FileSenderRequest>,
    pub file_receiver_request: Option<FileReceiverRequest>,

    // chunking info
    pub total_chunk_indices: HashSet<u64>,
    pub responsible_chunk_indices: HashSet<u64>,
    pub requested_chunk_indices: HashSet<u64>,
    pub downloaded_chunk_indices: HashSet<u64>,
}

impl FileSerializable for Transfer {}

impl Transfer {
    pub fn new(
        file_id: FileId,
        senders: Vec<IpAddr>,
        receivers: Vec<IpAddr>,
        chunk_size: u16,
    ) -> Result<Self, DgetError> {
        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
        info!("creating new transfer at time '{timestamp}'");
        let session_id = build_session_id(file_id, chunk_size, timestamp);
        let senders_as_u128s: Vec<u128> = senders.iter().map(|s| ip_addr_to_u128(s)).collect();
        let receivers_as_u128s: Vec<u128> = receivers.iter().map(|r| ip_addr_to_u128(r)).collect();
        let file_sender_request = FileSenderRequest::new(
            session_id,
            file_id,
            chunk_size,
            &senders_as_u128s,
            &receivers_as_u128s,
        )?;

        Ok(Transfer {
            session_id,
            file_id,
            senders: HashSet::from_iter(senders.iter().copied()), // TODO: can it be done without copying?
            receivers: HashSet::from_iter(receivers.iter().copied()),
            chunk_size,
            am_sender: false,
            am_receiver: false,
            am_initiator: true,
            initiator_addr: None,
            local_file_path: None,
            send_file_sender_response: false,
            senders_requested: HashSet::new(),
            file_sender_request: Some(file_sender_request),
            send_file_receiver_requests: false,
            receivers_requested: HashSet::new(),
            file_receiver_request: None,
            senders_not_responded_to: HashSet::new(),
            total_chunk_indices: HashSet::new(),
            responsible_chunk_indices: HashSet::new(),
            downloaded_chunk_indices: HashSet::new(),
            requested_chunk_indices: HashSet::new(),
            sender_id: None,
            receiver_id: None,
            outgoing_chunk_indices: HashMap::new(),
            done: false,
            valid_senders: HashSet::new(),
        })
    }

    pub fn existing_from_session_id_or_none(
        session_id: &SessionId,
    ) -> Result<Option<Transfer>, DgetError> {
        let transfer_file_path = Transfer::get_file_path_from_session_id(&session_id)?;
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
        Ok(existing_transfer)
    }

    pub fn from_file_sender_request(request: &FileSenderRequest) -> Self {
        Transfer {
            session_id: request.session_id,
            file_id: request.file_id,
            senders: u128_boxed_slice_to_ip_addr_hash_set(&request.senders),
            receivers: u128_boxed_slice_to_ip_addr_hash_set(&request.receivers),
            chunk_size: request.chunk_size,
            local_file_path: None,
            am_sender: false,
            am_receiver: false,
            am_initiator: false,
            initiator_addr: None,
            send_file_sender_response: false,
            senders_requested: HashSet::new(),
            file_sender_request: Some(request.clone()),
            send_file_receiver_requests: false,
            receivers_requested: HashSet::new(),
            file_receiver_request: None,
            senders_not_responded_to: HashSet::new(),
            total_chunk_indices: HashSet::new(),
            responsible_chunk_indices: HashSet::new(),
            downloaded_chunk_indices: HashSet::new(),
            requested_chunk_indices: HashSet::new(),
            sender_id: Some(request.sender_id),
            receiver_id: None,
            outgoing_chunk_indices: HashMap::new(),
            done: false,
            valid_senders: HashSet::new(),
        }
    }

    pub fn update_from_file_sender_request(&mut self, request: &FileSenderRequest) {
        self.senders = u128_boxed_slice_to_ip_addr_hash_set(&request.senders);
        self.receivers = u128_boxed_slice_to_ip_addr_hash_set(&request.receivers);
        self.sender_id = Some(request.sender_id);
        self.file_sender_request = Some(request.clone());
    }

    pub fn from_file_receiver_request(request: &FileReceiverRequest) -> Self {
        Transfer {
            session_id: request.session_id,
            file_id: request.file_id,
            senders: u128_boxed_slice_to_ip_addr_hash_set(&request.senders),
            receivers: u128_boxed_slice_to_ip_addr_hash_set(&request.receivers),
            chunk_size: request.chunk_size,
            local_file_path: None,
            am_sender: false,
            am_receiver: false,
            am_initiator: false,
            initiator_addr: None,
            send_file_sender_response: false,
            senders_requested: HashSet::new(),
            file_sender_request: None,
            send_file_receiver_requests: false,
            receivers_requested: HashSet::new(),
            file_receiver_request: Some(request.clone()),
            senders_not_responded_to: HashSet::new(),
            total_chunk_indices: HashSet::new(),
            responsible_chunk_indices: HashSet::new(),
            downloaded_chunk_indices: HashSet::new(),
            requested_chunk_indices: HashSet::new(),
            sender_id: None,
            receiver_id: Some(request.receiver_id),
            outgoing_chunk_indices: HashMap::new(),
            done: false,
            valid_senders: HashSet::new(),
        }
    }

    pub fn update_from_file_receiver_request(&mut self, request: &FileReceiverRequest) {
        self.senders = u128_boxed_slice_to_ip_addr_hash_set(&request.senders);
        self.receivers = u128_boxed_slice_to_ip_addr_hash_set(&request.receivers);
        self.receiver_id = Some(request.receiver_id);
        self.file_receiver_request = Some(request.clone());
    }

    pub fn build_file_receiver_request(&self) -> Result<FileReceiverRequest, DgetError> {
        let Some(file_path) = &self.local_file_path else {
            return Err(DgetError::TransferError(TransferErrorKind::MissingFilePath));
        };

        let mut file = OpenOptions::new()
            .read(true)
            .write(false)
            .create(false)
            .open(&file_path)?;

        let mut file_buffer = vec![];

        file.lock()?;
        let file_size = file.read_to_end(&mut file_buffer)?;
        file.unlock()?;

        let Ok(file_size_u64) = u64::try_from(file_size) else {
            return Err(DgetError::TransferError(
                TransferErrorKind::FileSizeTooBigForU64(file_size),
            ));
        };

        let Some(file_name_os_str) = file_path.file_name() else {
            return Err(DgetError::TransferError(TransferErrorKind::FileNameEmpty));
        };

        let Some(file_name_str) = file_name_os_str.to_str() else {
            return Err(DgetError::TransferError(
                TransferErrorKind::FileNameInvalidUnicode,
            ));
        };

        let file_chunks = build_file_chunks(&file_buffer, self.chunk_size);
        let file_hash_tree = build_file_hash_tree(&file_chunks, MAX_FILE_HASH_TREE_HEIGHT)?;

        Ok(FileReceiverRequest::new(
            self.session_id,
            self.file_id,
            self.chunk_size,
            &ip_addr_hash_set_to_u128_vec(&self.senders).into_boxed_slice(),
            &ip_addr_hash_set_to_u128_vec(&self.receivers).into_boxed_slice(),
            file_size_u64,
            file_name_str,
            &file_hash_tree,
        )?)
    }

    pub fn from_session_id(session_id: SessionId) -> Result<Self, DgetError> {
        let transfer_file_path = Self::get_file_path_from_session_id(&session_id)?;
        Ok(Transfer::from_file_path(&transfer_file_path)?)
    }

    pub fn to_file(&self) -> Result<(), DgetError> {
        self.to_file_path(&Self::get_file_path_from_session_id(&self.session_id)?)?;
        Ok(())
    }

    pub fn get_file_path_from_session_id(session_id: &SessionId) -> Result<PathBuf, DgetError> {
        Ok(Paths::new()?
            .transfer_dir_path
            .join(Self::get_file_name_from_session_id(session_id)))
    }

    pub fn get_file_path(&self) -> Result<PathBuf, DgetError> {
        Ok(Self::get_file_path_from_session_id(&self.session_id)?)
    }

    pub fn get_file_name_from_session_id(session_id: &SessionId) -> String {
        format!("{}.toml", const_hex::encode(session_id))
    }

    pub fn get_chunk_dir_path(&self) -> Result<PathBuf, DgetError> {
        let chunk_dir_path = Paths::new()?
            .chunks_dir_path
            .join(const_hex::encode(&self.session_id));
        fs::create_dir_all(&chunk_dir_path)?;

        Ok(chunk_dir_path)
    }

    pub fn get_chunk_file_path(&self, chunk_index: u64) -> Result<PathBuf, DgetError> {
        Ok(self
            .get_chunk_dir_path()?
            .join(format!("{chunk_index}.chunk")))
    }

    pub fn send_file_sender_requests_if_necessary(&mut self) -> Result<(), DgetError> {
        if self
            .senders
            .iter()
            .all(|s| self.senders_requested.contains(s))
        {
            return Ok(());
        }

        let Some(request) = &self.file_sender_request else {
            warn!("should send FileSenderRequests, but file_sender_request is None");
            return Ok(());
        };

        for &sender in &self.senders {
            let mut request = request.clone();
            let Some(sender_index) = get_addr_index_from_u128s(&sender, &request.senders) else {
                return Err(DgetError::TransferError(
                    TransferErrorKind::AddrIsNotASender(sender),
                ));
            };
            request.sender_id = sender_index as u8; // TODO: unchecked
            let payload = Payload::FileSenderRequest(request);
            let packet = build_packet_for_payload(payload)?;
            debug!("sending FileSenderRequest to {}", sender);
            send_packet_wait_for_ack(&packet, &sender)?;
            info!("sent FileSenderRequest to {}", sender);
            self.senders_requested.insert(sender);
        }

        // NOTE: this is to avoid race conditions
        // TODO: maybe have a Transfer::refresh(&self) that reads the file sets self to it?
        thread::sleep(Duration::from_millis(500)); // FIXME: ugly hack for a race condition
        let mut transfer = Transfer::from_file_path(&self.get_file_path()?)?;
        for &sender in &self.senders_requested {
            transfer.senders_requested.insert(sender);
        }
        transfer.to_file()?;
        *self = transfer;

        Ok(())
    }

    pub fn send_file_sender_responses_if_necessary(&mut self) -> Result<(), DgetError> {
        if !self.send_file_sender_response {
            return Ok(());
        }

        let Some(initiator_addr) = self.initiator_addr else {
            return Err(TransferError(TransferErrorKind::MissingInitiatorAddress));
        };

        let mut payload = Payload::FileSenderResponseDeniedUnknownFileId(self.session_id);
        let mut found_file_path: Option<PathBuf> = None;

        for file_path in Register::from_register_file_path()?.files {
            let Some(file_name_str) = file_path.file_name().unwrap_or_default().to_str() else {
                warn!("{:?} contains invalid unicode", file_path.file_name());
                continue;
            };
            if !fs::exists(&file_path)? {
                warn!("{file_path:?} does not exist");
                continue;
            }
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
            if file_id != self.file_id {
                continue;
            }
            let file_hash_tree = build_file_hash_tree(
                &build_file_chunks(&file_bytes[..file_length], self.chunk_size),
                MAX_FILE_HASH_TREE_HEIGHT,
            )?;
            if file_hash_tree.len() > MAX_FILE_HASH_TREE_SIZE {
                payload = Payload::FileSenderResponseDeniedFileHashTreeTooBig(self.session_id);
            } else {
                payload = Payload::FileSenderResponseOk(self.session_id);
            }
            found_file_path = Some(file_path);
            break;
        }

        debug!("sending {payload} to {initiator_addr}");
        let ok = match payload {
            Payload::FileSenderResponseOk(_) => true,
            _ => false,
        };
        let packet = build_packet_for_payload(payload)?;
        send_packet_wait_for_ack(&packet, &initiator_addr)?;
        info!("sent {} to {initiator_addr}", packet.payload);

        let mut transfer = Transfer::from_file_path(&self.get_file_path()?)?;
        transfer.send_file_sender_response = false;
        if ok {
            transfer.local_file_path = found_file_path;
            transfer.send_file_receiver_requests = true; // TODO
            let file_receiver_request = transfer.build_file_receiver_request()?;
            // the sender should have all chunk indices downloaded
            let mut chunk_indices = HashSet::<u64>::new();
            for i in 0..get_chunk_amount(
                file_receiver_request.file_size,
                file_receiver_request.chunk_size,
            ) {
                chunk_indices.insert(i);
            }
            transfer.total_chunk_indices = chunk_indices.clone();
            transfer.downloaded_chunk_indices = chunk_indices;
            transfer.file_receiver_request = Some(file_receiver_request);
        };

        transfer.to_file()?;
        *self = transfer;

        Ok(())
    }

    pub fn send_file_receiver_requests_if_necessary(&mut self) -> Result<(), DgetError> {
        if !self.send_file_receiver_requests {
            return Ok(());
        }
        if self
            .receivers
            .iter()
            .all(|r| self.receivers_requested.contains(r))
        {
            return Ok(());
        }
        let Some(file_receiver_request) = &self.file_receiver_request else {
            warn!("should send FileReceiverRequests, but file_receiver_request is None");
            return Ok(());
        };

        for &receiver in &self
            .receivers
            .difference(&self.receivers_requested)
            .copied()
            .collect::<HashSet<IpAddr>>()
        {
            let mut request = file_receiver_request.clone();
            let Some(receiver_index) = get_addr_index_from_u128s(&receiver, &request.receivers)
            else {
                return Err(DgetError::TransferError(
                    TransferErrorKind::AddrIsNotAReceiver(receiver),
                ));
            };
            request.receiver_id = receiver_index as u8; // TODO: unchecked
            let payload = Payload::FileReceiverRequest(request);
            let packet = build_packet_for_payload(payload)?;
            debug!("sending FileReceiverRequest to {receiver}");
            send_packet_wait_for_ack(&packet, &receiver)?;
            info!("sent FileReceiverRequest to {receiver}");
            self.receivers_requested.insert(receiver);
        }

        // NOTE: below is to avoid race conditions
        let mut transfer = Transfer::from_file_path(&self.get_file_path()?)?;
        for &receiver in &self.receivers_requested {
            transfer.receivers_requested.insert(receiver);
        }
        transfer.to_file()?;
        *self = transfer;

        Ok(())
    }

    pub fn send_file_receiver_responses_if_necessary(&mut self) -> Result<(), DgetError> {
        if self.senders_not_responded_to.len() < 1 {
            return Ok(());
        }

        let payload = Payload::FileReceiverResponseOk(self.session_id);
        let packet = build_packet_for_payload(payload)?;
        let mut senders_responded_to: HashSet<IpAddr> = HashSet::new();
        for sender in &self.senders_not_responded_to {
            debug!("sending FileReceiverResponseOk to {sender}");
            send_packet_wait_for_ack(&packet, &sender)?;
            info!("sent FileReceiverResponseOk to {sender}");
            senders_responded_to.insert(sender.to_owned());
        }

        let mut transfer = Transfer::from_file_path(&self.get_file_path()?)?;
        for sender in senders_responded_to {
            transfer.senders_not_responded_to.remove(&sender);
            transfer.valid_senders.insert(sender);
        }

        transfer.to_file()?;
        *self = transfer;

        Ok(())
    }

    pub fn send_chunk_transfer_requests_if_necessary(&mut self) -> Result<(), DgetError> {
        // TODO: the chunk distribution parts of step 1 and 2 are very similar. maybe refactor into function?
        // FIXME: also, the size of the request is not checked.
        //        this could go wrong if too many chunks are requested in one request packet, so they should be spread out
        //        should be very simple to fix with a counter.
        if self.requested_chunk_indices == self.total_chunk_indices {
            return Ok(());
        }
        if self.valid_senders != self.senders {
            warn!("should send ChunkTransferRequests but valid_senders != senders");
            return Ok(());
        }

        let Some(file_receiver_request) = &self.file_receiver_request else {
            warn!("should send ChunkTransferRequests but file_receiver_request is None");
            return Ok(());
        };

        // 1. send chunk requests to the senders
        //      the sender distribution is computed by filtering the indices
        let indices_to_request_from_senders = self
            .responsible_chunk_indices
            .difference(&self.requested_chunk_indices)
            .copied()
            .collect::<HashSet<u64>>();
        let senders_count = self.senders.len() as u64; // TODO: unchecked
        for sender in &self.senders {
            let Some(sender_id) = get_addr_index_from_u128s(sender, &file_receiver_request.senders)
            else {
                warn!("could not find sender '{sender}' in file_receiver_request.senders");
                continue;
            };
            let mut sender_indices: Vec<u64> = indices_to_request_from_senders
                .iter()
                .filter(|&j| (j + sender_id as u64) % senders_count == 0) // TODO: unchecked
                .copied()
                .collect();
            if sender_indices.len() > MAX_CHUNK_INDICES_PER_REQUEST {
                sender_indices.drain(MAX_CHUNK_INDICES_PER_REQUEST - 1..);
            }
            if sender_indices.len() < 1 {
                info!("skipping ChunkTransferRequest to '{sender}' with 0 indices");
                continue;
            }
            let request = ChunkTransferRequest::new(self.session_id, &sender_indices)?;
            let payload = Payload::ChunkTransferRequest(request);
            let packet = build_packet_for_payload(payload)?;
            send_packet_wait_for_ack(&packet, sender)?;
            for chunk_index in sender_indices {
                self.requested_chunk_indices.insert(chunk_index);
            }
        }

        // 2. construct chunk requests to other receivers
        //      the receiver distribution is computed
        //      in order to find out which receivers
        //      are responsible for which chunk indices
        let indices_to_request_from_receivers = self
            .total_chunk_indices
            .difference(&self.responsible_chunk_indices)
            .copied()
            .collect::<HashSet<u64>>()
            .difference(&self.requested_chunk_indices)
            .copied()
            .collect::<HashSet<u64>>();

        let receivers_count = self.receivers.len() as u64; // TODO: unchecked
        for receiver in &self.receivers {
            let Some(receiver_id) =
                get_addr_index_from_u128s(receiver, &file_receiver_request.receivers)
            else {
                warn!("could not find receiver '{receiver}' in file_receiver_request.receivers");
                continue;
            };
            let mut receiver_indices: Vec<u64> = indices_to_request_from_receivers
                .iter()
                .filter(|&j| (j + receiver_id as u64) % receivers_count == 0) // TODO: unchecked
                .copied()
                .collect();
            if receiver_indices.len() > MAX_CHUNK_INDICES_PER_REQUEST {
                receiver_indices.drain(MAX_CHUNK_INDICES_PER_REQUEST - 1..);
            }
            if receiver_indices.len() < 1 {
                info!("skipping ChunkTransferRequest to receiver '{receiver}' with 0 indices");
                continue;
            }
            let request = ChunkTransferRequest::new(self.session_id, &receiver_indices)?;
            let payload = Payload::ChunkTransferRequest(request);
            let packet = build_packet_for_payload(payload)?;
            send_packet_wait_for_ack(&packet, receiver)?;
            for chunk_index in receiver_indices {
                self.requested_chunk_indices.insert(chunk_index);
            }
        }

        // NOTE: to avoid race conditions
        let mut transfer = Transfer::from_file_path(&self.get_file_path()?)?;
        for &chunk_index in &self.requested_chunk_indices {
            transfer.requested_chunk_indices.insert(chunk_index);
        }
        transfer.to_file()?;
        *self = transfer;
        Ok(())
    }

    pub fn send_chunk_transfer_responses_if_necessary(&mut self) -> Result<(), DgetError> {
        if self
            .outgoing_chunk_indices
            .values()
            .all(|set| set.is_empty())
        {
            return Ok(());
        }

        let file_chunk_hash_map = if let Some(file_path) = &self.local_file_path {
            // if a sender, build chunks from original file
            let mut file = OpenOptions::new()
                .read(true)
                .write(false)
                .create(false)
                .open(&file_path)?;

            let mut file_buffer = vec![];

            file.lock()?;
            file.read_to_end(&mut file_buffer)?;
            file.unlock()?;

            let mut file_chunk_hash_map = HashMap::new();
            let file_chunks = build_file_chunks(&file_buffer, self.chunk_size);

            for i in 0..file_chunks.len() {
                file_chunk_hash_map.insert(i as u64, file_chunks[i].clone()); // FIXME: this clones memory that should be moved but
            }
            file_chunk_hash_map
        } else {
            // if a receiver, build chunks from chunks directory
            let mut file_chunk_hash_map = HashMap::new();
            for &index in &self.downloaded_chunk_indices {
                let chunk_file_path = self.get_chunk_file_path(index)?; // FIXME: this means a new Paths object is constructed for every chunk
                let mut chunk_file = OpenOptions::new()
                    .read(true)
                    .write(false)
                    .create(false)
                    .open(chunk_file_path)?;
                let mut file_buffer = vec![];
                chunk_file.lock()?;
                chunk_file.read_to_end(&mut file_buffer)?;
                chunk_file.unlock()?;
                file_chunk_hash_map.insert(index, file_buffer.into_boxed_slice());
            }
            file_chunk_hash_map
        };

        // TODO: optimization
        let mut sent_indices_map: HashMap<IpAddr, HashSet<u64>> = HashMap::new();
        for (addr, indices) in &self.outgoing_chunk_indices {
            // remove indices that are not available to send
            let indices: HashSet<u64> = indices
                .intersection(&self.downloaded_chunk_indices)
                .copied()
                .collect();
            if indices.is_empty() {
                continue;
            }
            info!("sending {indices:?} to {addr}");
            let mut sent_indices_set = HashSet::new();
            for index in &indices {
                let Some(chunk_data) = file_chunk_hash_map.get(index) else {
                    debug!("can't send chunk index {index}");
                    continue;
                };
                let response = ChunkTransferResponse::new(self.session_id, *index, chunk_data)?;
                let payload = Payload::ChunkTransferResponseOk(response);
                let packet = build_packet_for_payload(payload)?;
                debug!("sending chunk '{index}' to {addr}");
                send_packet_wait_for_ack(&packet, &addr)?;
                debug!("sent chunk '{index}' to {addr}");
                sent_indices_set.insert(*index);
            }
            if sent_indices_set.is_empty() {
                continue;
            }
            sent_indices_map.insert(*addr, sent_indices_set);
        }

        if sent_indices_map.len() < 1 {
            return Ok(());
        }

        // NOTE: to avoid race conditions
        let mut transfer = Transfer::from_file_path(&self.get_file_path()?)?;
        for (addr, sent_indices_set) in sent_indices_map {
            // TODO: could be improved?
            let Some(outgoing_indices_set) = transfer.outgoing_chunk_indices.get_mut(&addr) else {
                warn!("sent chunk to address not in `outgoing_chunk_indices`");
                continue;
            };
            for index in sent_indices_set {
                outgoing_indices_set.remove(&index);
            }
            if outgoing_indices_set.is_empty() {
                transfer.outgoing_chunk_indices.remove(&addr);
            }
        }

        transfer.to_file()?;
        *self = transfer;

        Ok(())
    }

    pub fn finalize_transfer_if_possible(&mut self) -> Result<(), DgetError> {
        if self.downloaded_chunk_indices != self.total_chunk_indices {
            return Ok(());
        }
        if self.outgoing_chunk_indices.values().any(|s| !s.is_empty()) {
            return Ok(());
        }

        let Some(file_receiver_request) = &self.file_receiver_request else {
            warn!("trying to finalize transfer but file_receiver_request is None");
            return Ok(());
        };

        let mut local_file_chunks: Vec<Box<[u8]>> = vec![];
        let mut downloaded_chunk_indices_vec: Vec<u64> =
            self.downloaded_chunk_indices.iter().copied().collect();
        downloaded_chunk_indices_vec.sort(); // in ascending order

        // 1. read local file chunks into separate buffers
        for index in downloaded_chunk_indices_vec {
            let file_path = self.get_chunk_file_path(index)?; // FIXME: this means a new Paths object is constructed for every chunk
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

        // 2. build local file hash tree and compare against received file hash tree
        let local_file_hash_tree =
            build_file_hash_tree(&local_file_chunks, MAX_FILE_HASH_TREE_HEIGHT)?;

        let wrong_indices = compare_file_hash_trees(
            &file_receiver_request.file_hash_tree,
            &local_file_hash_tree,
            self.total_chunk_indices.len(),
        )?;

        // 3. re-request chunks with incorrect hashes
        if wrong_indices.len() > 0 {
            let mut transfer = Transfer::from_file_path(&self.get_file_path()?)?;
            for index in wrong_indices {
                let index_u64 = index as u64; // TODO: unchecked
                transfer.downloaded_chunk_indices.remove(&index_u64);
                transfer.requested_chunk_indices.remove(&index_u64); // to re-request
                info!("re-requesting index {index} as it has incorrect hash")
            }
            transfer.to_file()?;
            *self = transfer;
            return Ok(());
        }

        // 4. finalize transfer and build file if we made it to this point
        let mut local_file_buffer: Vec<u8> = vec![];
        for chunk in local_file_chunks {
            local_file_buffer.append(&mut chunk.into_vec());
        }
        // removes padding
        local_file_buffer.truncate(file_receiver_request.file_size as usize); // TODO: unchecked

        let paths = Paths::new()?;
        let download_dir = paths.downloads_dir;
        let local_file_path =
            download_dir.join(String::from(file_receiver_request.file_name.clone()));
        let mut local_file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(&local_file_path)?;
        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
        info!(
            "transfer complete at time: '{timestamp}' - saving as '{local_file_path:?}', cleaning chunks, and adding file to register"
        );
        local_file.lock()?;
        local_file.write_all(&local_file_buffer)?;
        local_file.unlock()?;

        // NOTE: to avoid race conditions
        let mut transfer = Transfer::from_file_path(&self.get_file_path()?)?;
        transfer.done = true;
        transfer.downloaded_chunk_indices = HashSet::new(); // because the actual chunk files are deleted right after
        transfer.to_file()?;
        if transfer.local_file_path.is_none() {
            transfer.local_file_path = Some(local_file_path.clone());
        }
        *self = transfer;

        // 5. delete up the downloaded chunks
        fs::remove_dir_all(self.get_chunk_dir_path()?)?;

        // 6. add the newly downloaded file to register
        Register::add_path_to_register(&local_file_path)?;

        Ok(())
    }
}

fn ip_addr_to_u128(ip_addr: &IpAddr) -> u128 {
    let bytes = match ip_addr {
        IpAddr::V4(ipv4_addr) => ipv4_addr.to_ipv6_mapped().octets(),
        IpAddr::V6(ipv6_addr) => ipv6_addr.octets(),
    };
    u128::from_le_bytes(bytes)
}

fn u128_boxed_slice_to_ip_addr_hash_set(boxed_slice: &[u128]) -> HashSet<IpAddr> {
    boxed_slice
        .iter()
        .map(|u| IpAddr::from(u.to_le_bytes()).to_canonical())
        .collect()
}

fn ip_addr_hash_set_to_u128_vec(hash_set: &HashSet<IpAddr>) -> Vec<u128> {
    hash_set.iter().map(|a| ip_addr_to_u128(a)).collect()
}

fn get_addr_index_from_u128s(addr: &IpAddr, boxed_slice: &[u128]) -> Option<usize> {
    let addr_bytes = match addr {
        IpAddr::V4(ipv4_addr) => ipv4_addr.to_ipv6_mapped().octets(),
        IpAddr::V6(ipv6_addr) => ipv6_addr.octets(),
    };
    let addr_as_u128 = u128::from_le_bytes(addr_bytes);
    boxed_slice.iter().position(|&a| a == addr_as_u128)
}
