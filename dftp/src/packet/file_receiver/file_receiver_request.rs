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

#[cfg(test)]
mod tests {
    use core::net::Ipv4Addr;

    use alloc::boxed::Box;

    use crate::{
        file::{
            file_chunk::build_file_chunks,
            file_hash_tree::{FileHashTree, build_file_hash_tree},
            file_id::build_file_id,
        },
        packet::file_receiver::FileReceiverRequest,
        session::session_id::build_session_id,
    };

    #[test]
    fn test_file_receiver_request_new_ok() {
        let timestamp = 123456789u64;
        let file_name = "MyFileName.txt";
        let file_data = "My file's data is this text.";
        let file_id = build_file_id(file_name, file_data.as_bytes());
        let chunk_size = 2u16;
        let session_id = build_session_id(file_id, chunk_size, timestamp);
        let senders = [Ipv4Addr::new(192, 181, 1, 100).to_ipv6_mapped().to_bits()];
        let receivers = [
            Ipv4Addr::new(192, 181, 1, 125).to_ipv6_mapped().to_bits(),
            Ipv4Addr::new(192, 181, 1, 175).to_ipv6_mapped().to_bits(),
        ];
        // let file_chunks = build_file_chunks(file_data.as_bytes(), chunk_size);
        // let file_hash_tree = build_file_hash_tree(file_chunks.into());
        let file_hash_tree: Box<FileHashTree> = vec![].into();
        let request = FileReceiverRequest::new(
            session_id,
            file_id,
            chunk_size,
            &senders,
            &receivers,
            file_data.len() as u64,
            file_name,
            &file_hash_tree,
        )
        .unwrap();

        assert_eq!(request.session_id, session_id);
        assert_eq!(request.file_id, file_id);
        assert_eq!(request.chunk_size, chunk_size);
        assert_eq!(request.senders_length, senders.len() as u8);
        for i in 0..senders.len() {
            assert_eq!(request.senders[i], senders[i]);
        }
        assert_eq!(request.receivers_length, receivers.len() as u8);
        for i in 0..receivers.len() {
            assert_eq!(request.receivers[i], receivers[i]);
        }
        assert_eq!(request.file_size, file_data.len() as u64);
        assert_eq!(request.file_name_length, file_name.len() as u8);
        assert_eq!(request.file_name, file_name.into());
        assert_eq!(request.file_hash_tree_length, file_hash_tree.len() as u16);
        for i in 0..file_hash_tree.len() {
            assert_eq!(request.file_hash_tree[i], file_hash_tree[i]);
        }
    }
}
