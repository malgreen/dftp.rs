use std::{
    collections::{HashMap, HashSet},
    net::IpAddr,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use dftp::{
    file::file_id::FileId,
    payload::{file_receiver::FileReceiverRequest, file_sender::FileSenderRequest},
    session::session_id::{SessionId, build_session_id},
};
use serde::{Deserialize, Serialize};

use crate::{core::paths::Paths, error::DgetError, traits::FileSerializable};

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

    pub src_file_path: Option<PathBuf>,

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
    pub receiver_responses: HashMap<IpAddr, bool>,
    pub file_receiver_request: Option<FileReceiverRequest>,

    pub ok_senders: HashSet<IpAddr>, // senders that have responded with Ok
    pub ok_receivers: HashSet<IpAddr>, // receivers that have responded with Ok
    pub missing_chunks: HashSet<u64>, // TODO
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
            src_file_path: None,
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
            missing_chunks: HashSet::new(),
            ok_senders: HashSet::new(),
            ok_receivers: HashSet::new(),
        })
    }

    pub fn from_file_sender_request(request: &FileSenderRequest) -> Self {
        Transfer {
            session_id: request.session_id,
            file_id: request.file_id,
            senders: request
                .senders
                .iter()
                .map(|s| IpAddr::from(s.to_le_bytes()))
                .collect(),
            receivers: request
                .receivers
                .iter()
                .map(|r| IpAddr::from(r.to_le_bytes()))
                .collect(),
            chunk_size: request.chunk_size,
            src_file_path: None,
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
            missing_chunks: HashSet::new(),
            ok_senders: HashSet::new(),
            ok_receivers: HashSet::new(),
        }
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
}

fn ip_addr_to_u128(ip_addr: &IpAddr) -> u128 {
    let bytes = match ip_addr {
        IpAddr::V4(ipv4_addr) => ipv4_addr.to_ipv6_mapped().octets(),
        IpAddr::V6(ipv6_addr) => ipv6_addr.octets(),
    };
    u128::from_le_bytes(bytes)
}
