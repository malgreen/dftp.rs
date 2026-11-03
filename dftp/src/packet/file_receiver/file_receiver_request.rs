use alloc::boxed::Box;

use crate::{
    constants::{
        MAX_FILE_HASH_TREE_NODES, MAX_FILE_NAME_LENGTH, MAX_RECEIVERS, MAX_SENDERS, MIN_RECEIVERS,
        MIN_SENDERS,
    },
    file::{
        file_hash_tree::{self, FileHashTree},
        file_id::FileId,
    },
    packet::file_receiver::{FileReceiverError, FileReceiverErrorKind},
    session::session_id::SessionId,
};

#[derive(Debug)]
pub struct FileReceiverRequest {
    pub session_id: SessionId,
    pub file_id: FileId,
    pub chunk_size: u16,
    pub senders_length: u8,
    pub senders: Box<[u128]>,
    pub receivers_length: u8,
    pub receivers: Box<[u128]>,
    pub file_size: u64,
    pub file_name_length: u8,
    pub file_name: Box<str>,
    pub file_hash_tree_length: u16,
    pub file_hash_tree: Box<FileHashTree>,
}

impl FileReceiverRequest {
    pub fn new(
        session_id: SessionId,
        file_id: FileId,
        chunk_size: u16,
        senders: &[u128],
        receivers: &[u128],
        file_size: u64,
        file_name: &str,
        file_hash_tree: &FileHashTree,
    ) -> Result<FileReceiverRequest, FileReceiverError> {
        if senders.len() < MIN_SENDERS {
            return Err(FileReceiverError {
                kind: FileReceiverErrorKind::RequestNotEnoughSenders,
            });
        }
        if senders.len() > MAX_SENDERS {
            return Err(FileReceiverError {
                kind: FileReceiverErrorKind::RequestTooManySenders,
            });
        }

        if receivers.len() < MIN_RECEIVERS {
            return Err(FileReceiverError {
                kind: FileReceiverErrorKind::RequestNotEnoughReceivers,
            });
        }
        if receivers.len() > MAX_RECEIVERS {
            return Err(FileReceiverError {
                kind: FileReceiverErrorKind::RequestTooManyReceivers,
            });
        }

        if file_name.len() > MAX_FILE_NAME_LENGTH {
            return Err(FileReceiverError {
                kind: FileReceiverErrorKind::RequestFileNameTooShort,
            });
        }

        if file_hash_tree.len() > MAX_FILE_HASH_TREE_NODES {
            return Err(FileReceiverError {
                kind: FileReceiverErrorKind::RequestFileHashTreeTooManyNodes,
            });
        }

        Ok(FileReceiverRequest {
            session_id,
            file_id,
            chunk_size,
            senders_length: senders.len() as u8,
            senders: senders.into(),
            receivers_length: receivers.len() as u8,
            receivers: receivers.into(),
            file_size: file_size,
            file_name_length: file_name.len() as u8,
            file_name: file_name.into(),
            file_hash_tree_length: file_hash_tree.len() as u16,
            file_hash_tree: file_hash_tree.into(),
        })
    }
}
