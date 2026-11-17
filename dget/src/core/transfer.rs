use std::{
    net::{IpAddr, Ipv4Addr},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use dftp::{
    file::file_id::FileId,
    payload::{file_receiver::FileReceiverRequest, file_sender::FileSenderRequest},
    session::session_id::{SessionId, build_session_id},
};
use serde::{Deserialize, Serialize};

use crate::error::DgetError;

#[derive(Serialize, Deserialize)]
pub struct Transfer {
    pub session_id: SessionId,
    pub file_id: FileId,
    pub senders: Vec<IpAddr>,
    pub receivers: Vec<IpAddr>,
    // pub file_path: FilePath
    pub src_file_path: Option<PathBuf>,

    pub waiting_to_send_file_sender_request: bool,
    pub waiting_to_send_file_sender_response: bool,
    pub waiting_for_file_sender_response: bool,
    pub senders_requested: Vec<IpAddr>,
    pub senders_responded: Vec<IpAddr>,
    pub file_sender_request: FileSenderRequest,

    pub waiting_to_send_file_receiver_request: bool,
    pub waiting_to_send_file_receiver_response: bool,
    pub waiting_for_file_receiver_response: bool,
    pub receivers_requested: Vec<IpAddr>,
    pub receivers_responded: Vec<IpAddr>,
    pub file_receiver_request: Option<FileReceiverRequest>,

    pub missing_chunks: Vec<u64>, // TODO
}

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
            senders,
            receivers,
            src_file_path: None,
            waiting_to_send_file_sender_request: false,
            waiting_to_send_file_sender_response: false,
            waiting_for_file_sender_response: false,
            senders_requested: vec![],
            senders_responded: vec![],
            file_sender_request: file_sender_request,
            waiting_to_send_file_receiver_request: false,
            waiting_to_send_file_receiver_response: false,
            waiting_for_file_receiver_response: false,
            receivers_requested: vec![],
            receivers_responded: vec![],
            file_receiver_request: None,
            missing_chunks: vec![], // TODO
        })
    }
}

fn ip_addr_to_u128(ip_addr: &IpAddr) -> u128 {
    let bytes = match ip_addr {
        IpAddr::V4(ipv4_addr) => ipv4_addr.to_ipv6_mapped().octets(),
        IpAddr::V6(ipv6_addr) => ipv6_addr.octets(),
    };
    u128::from_le_bytes(bytes)
}
