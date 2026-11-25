use std::{
    collections::{HashMap, HashSet},
    fs::{self, OpenOptions},
    io::Read,
    net::IpAddr,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use dftp::{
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

pub const MAX_FILE_HASH_TREE_NODE_COUNT: usize = 1780;

#[derive(Serialize, Deserialize)]
pub struct Transfer {
    // TODO: remove unused fields
    pub session_id: SessionId,
    pub file_id: FileId,
    pub senders: HashSet<IpAddr>,
    pub receivers: HashSet<IpAddr>,
    pub chunk_size: u16,

    pub am_sender: bool,    // set to true if a FileSenderRequest is received
    pub am_receiver: bool,  // set to true if a FileReceiverRequest is received
    pub am_initiator: bool, // set to true if constructing a new transfer
    pub initiator_addr: Option<IpAddr>, // only needed for non-initiators
    pub sender_file_path: Option<PathBuf>, // used by senders

    pub sender_id: Option<u8>,   // only used when acting as a sender
    pub receiver_id: Option<u8>, // only used when acting as a receiver

    pub waiting_to_send_file_sender_request: bool,
    pub waiting_to_send_file_sender_response: bool,
    pub waiting_for_file_sender_response: bool,
    pub senders_requested: HashSet<IpAddr>,
    pub sender_responses: HashMap<IpAddr, bool>,
    pub file_sender_request: Option<FileSenderRequest>,

    pub waiting_to_send_file_receiver_request: bool,
    pub waiting_to_send_file_receiver_response: bool,
    pub waiting_for_file_receiver_response: bool,
    pub receivers_requested: HashSet<IpAddr>,
    pub senders_need_response: HashSet<IpAddr>,
    pub receiver_responses: HashMap<IpAddr, bool>,
    pub file_receiver_request: Option<FileReceiverRequest>,

    pub ok_senders: HashSet<IpAddr>, // senders that have responded with Ok
    pub ok_receivers: HashSet<IpAddr>, // receivers that have responded with Ok

    pub total_chunk_indices: HashSet<u64>,       // TODO: usage?
    pub responsible_chunk_indices: HashSet<u64>, // TODO: usage?
    pub requested_chunk_indices: HashSet<u64>,   // TODO: naming
    pub downloaded_chunk_indices: HashSet<u64>,  // TODO: naming

    pub chunk_indices_to_send: HashMap<IpAddr, HashSet<u64>>,
    pub done: bool,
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
            waiting_to_send_file_sender_request: false,
            waiting_to_send_file_sender_response: false,
            waiting_for_file_sender_response: false,
            senders_requested: HashSet::new(),
            sender_responses: HashMap::new(),
            file_sender_request: Some(file_sender_request),
            waiting_to_send_file_receiver_request: false,
            waiting_to_send_file_receiver_response: false,
            waiting_for_file_receiver_response: false,
            receivers_requested: HashSet::new(),
            receiver_responses: HashMap::new(),
            file_receiver_request: None,
            ok_senders: HashSet::new(),
            ok_receivers: HashSet::new(),
            senders_need_response: HashSet::new(),
            total_chunk_indices: HashSet::new(),
            responsible_chunk_indices: HashSet::new(),
            downloaded_chunk_indices: HashSet::new(),
            requested_chunk_indices: HashSet::new(),
            sender_id: None,
            receiver_id: None,
            chunk_indices_to_send: HashMap::new(),
            done: false,
        })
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
            waiting_to_send_file_sender_request: false,
            waiting_to_send_file_sender_response: false,
            waiting_for_file_sender_response: false,
            senders_requested: HashSet::new(),
            sender_responses: HashMap::new(),
            file_sender_request: Some(request.clone()),
            waiting_to_send_file_receiver_request: false,
            waiting_to_send_file_receiver_response: false,
            waiting_for_file_receiver_response: false,
            receivers_requested: HashSet::new(),
            receiver_responses: HashMap::new(),
            file_receiver_request: None,
            ok_senders: HashSet::new(),
            ok_receivers: HashSet::new(),
            senders_need_response: HashSet::new(),
            total_chunk_indices: HashSet::new(),
            responsible_chunk_indices: HashSet::new(),
            downloaded_chunk_indices: HashSet::new(),
            requested_chunk_indices: HashSet::new(),
            sender_id: Some(request.sender_id),
            receiver_id: None,
            chunk_indices_to_send: HashMap::new(),
            done: false,
        }
    }

    pub fn update_from_file_sender_request(&mut self, request: &FileSenderRequest) {
        self.senders = u128_boxed_slice_to_ip_addr_hash_set(&request.senders);
        self.receivers = u128_boxed_slice_to_ip_addr_hash_set(&request.receivers);
        self.sender_id = Some(request.sender_id);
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
            waiting_to_send_file_sender_request: false,
            waiting_to_send_file_sender_response: false,
            waiting_for_file_sender_response: false,
            senders_requested: HashSet::new(),
            sender_responses: HashMap::new(),
            file_sender_request: None,
            waiting_to_send_file_receiver_request: false,
            waiting_to_send_file_receiver_response: false,
            waiting_for_file_receiver_response: false,
            receivers_requested: HashSet::new(),
            receiver_responses: HashMap::new(),
            file_receiver_request: Some(request.clone()),
            ok_senders: HashSet::new(),
            ok_receivers: HashSet::new(),
            senders_need_response: HashSet::new(),
            total_chunk_indices: HashSet::new(),
            responsible_chunk_indices: HashSet::new(),
            downloaded_chunk_indices: HashSet::new(),
            requested_chunk_indices: HashSet::new(),
            sender_id: None,
            receiver_id: Some(request.receiver_id),
            chunk_indices_to_send: HashMap::new(),
            done: false,
        }
    }

    pub fn update_from_file_receiver_request(&mut self, request: &FileReceiverRequest) {
        self.senders = u128_boxed_slice_to_ip_addr_hash_set(&request.senders);
        self.receivers = u128_boxed_slice_to_ip_addr_hash_set(&request.receivers);
        self.receiver_id = Some(request.receiver_id);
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
        let file_hash_tree = build_file_hash_tree(&file_chunks)?;

        if file_hash_tree.len() > MAX_FILE_HASH_TREE_NODE_COUNT {
            return Err(DgetError::TransferError(
                TransferErrorKind::FileHashTreeTooLarge(file_hash_tree.len()),
            ));
        };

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
