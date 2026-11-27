use std::{
    collections::{HashMap, HashSet},
    fs::{self, OpenOptions},
    io::Read,
    net::IpAddr,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use dftp::{
    constants::MAX_FILE_HASH_TREE_HEIGHT,
    file::{file_chunk::build_file_chunks, file_hash_tree::build_file_hash_tree, file_id::FileId},
    payload::{file_receiver::FileReceiverRequest, file_sender::FileSenderRequest},
    session::session_id::{SessionId, build_session_id},
};
use serde::{Deserialize, Serialize};

use crate::{
    core::paths::Paths,
    error::{DgetError, TransferErrorKind},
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

    // initator-specific
    pub am_initiator: bool, // set to true if constructing a new transfer
    pub senders_requested: HashSet<IpAddr>,

    // sender-specific
    pub am_sender: bool,       // set to true if a FileSenderRequest is received
    pub sender_id: Option<u8>, // only used when acting as a sender
    pub sender_file_path: Option<PathBuf>, // used when construcing + sending chunks
    pub initiator_addr: Option<IpAddr>, // used to respond to FileSenderRequests
    pub send_file_sender_response: bool,
    pub send_file_receiver_requests: bool,
    pub receivers_requested: HashSet<IpAddr>,
    pub outgoing_chunk_indices: HashMap<IpAddr, HashSet<u64>>,

    // receiver-specific
    pub am_receiver: bool, // set to true if a FileReceiverRequest is received
    pub receiver_id: Option<u8>, // only used when acting as a receiver
    pub senders_not_responded: HashSet<IpAddr>,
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
            sender_file_path: None,
            send_file_sender_response: false,
            senders_requested: HashSet::new(),
            file_sender_request: Some(file_sender_request),
            send_file_receiver_requests: false,
            receivers_requested: HashSet::new(),
            file_receiver_request: None,
            senders_not_responded: HashSet::new(),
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
            sender_file_path: None,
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
            senders_not_responded: HashSet::new(),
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
            sender_file_path: None,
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
            senders_not_responded: HashSet::new(),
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
        let Some(file_path) = &self.sender_file_path else {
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
