use alloc::{boxed::Box, vec::Vec};

use crate::{
    constants::{
        MAX_FILE_HASH_TREE_SIZE, MAX_FILE_NAME_LENGTH, MAX_RECEIVERS, MAX_SENDERS, MIN_RECEIVERS,
        MIN_SENDERS,
    },
    file::{
        file_hash_tree::{FileHashTree, H256},
        file_id::FileId,
    },
    payload::file_receiver::{FileReceiverError, FileReceiverErrorKind},
    session::session_id::SessionId,
    traits::ByteSerializable,
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone)]
pub struct FileReceiverRequest {
    pub session_id: SessionId,
    pub file_id: FileId,
    pub receiver_id: u8, // should be set after construction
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

        if file_hash_tree.len() > MAX_FILE_HASH_TREE_SIZE {
            return Err(FileReceiverError {
                kind: FileReceiverErrorKind::RequestFileHashTreeTooManyNodes,
            });
        }

        Ok(FileReceiverRequest {
            session_id,
            file_id,
            receiver_id: 0,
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

impl ByteSerializable<FileReceiverRequest, FileReceiverError> for FileReceiverRequest {
    fn size_in_bytes(&self) -> usize {
        size_of::<SessionId>()
            + size_of::<FileId>()
            + size_of::<u8>()
            + size_of::<u16>()
            + size_of::<u8>()
            + (size_of::<u128>() * self.senders_length as usize)
            + size_of::<u8>()
            + (size_of::<u128>() * self.receivers_length as usize)
            + size_of::<u64>()
            + size_of::<u8>()
            + self.file_name_length as usize
            + size_of::<u16>()
            + (size_of::<H256>() * self.file_hash_tree_length as usize)
    }

    fn to_bytes_buffer(&self, buffer: &mut [u8]) -> Result<(), FileReceiverError> {
        if buffer.len() != self.size_in_bytes() {
            return Err(FileReceiverError {
                kind: FileReceiverErrorKind::RequestSerializationBufferWrongLength,
            });
        }

        let mut idx = 0;

        for byte in self.session_id {
            buffer[idx] = byte;
            idx += 1;
        }

        for byte in self.file_id {
            buffer[idx] = byte;
            idx += 1;
        }

        buffer[idx] = self.receiver_id;
        idx += 1;

        for byte in self.chunk_size.to_le_bytes() {
            buffer[idx] = byte;
            idx += 1;
        }

        buffer[idx] = self.senders_length;
        idx += 1;

        for sender in &self.senders {
            for byte in sender.to_le_bytes() {
                buffer[idx] = byte;
                idx += 1;
            }
        }

        buffer[idx] = self.receivers_length;
        idx += 1;

        for receiver in &self.receivers {
            for byte in receiver.to_le_bytes() {
                buffer[idx] = byte;
                idx += 1;
            }
        }

        for byte in self.file_size.to_le_bytes() {
            buffer[idx] = byte;
            idx += 1;
        }

        buffer[idx] = self.file_name_length;
        idx += 1;

        for &byte in self.file_name.as_bytes() {
            buffer[idx] = byte;
            idx += 1;
        }

        for byte in self.file_hash_tree_length.to_le_bytes() {
            buffer[idx] = byte;
            idx += 1;
        }

        // TODO: avoid cloning the tree?
        for hash in self.file_hash_tree.clone() {
            for byte in hash {
                buffer[idx] = byte;
                idx += 1;
            }
        }

        Ok(())
    }

    fn from_bytes(buffer: &[u8]) -> Result<FileReceiverRequest, FileReceiverError> {
        let mut idx = 0;

        let mut session_id: SessionId = [0u8; size_of::<SessionId>()];
        let Some(session_id_bytes) = buffer.get(idx..idx + size_of::<SessionId>()) else {
            return Err(FileReceiverError {
                kind: FileReceiverErrorKind::RequestDeserializationSessionIdMisformed,
            });
        };
        for (i, byte) in session_id_bytes.iter().enumerate() {
            session_id[i] = *byte;
        }
        idx += size_of::<SessionId>();

        let mut file_id: FileId = [0u8; size_of::<FileId>()];
        let Some(file_id_bytes) = buffer.get(idx..idx + size_of::<FileId>()) else {
            return Err(FileReceiverError {
                kind: FileReceiverErrorKind::RequestDeserializationFileIdMisformed,
            });
        };
        for (i, byte) in file_id_bytes.iter().enumerate() {
            file_id[i] = *byte;
        }
        idx += size_of::<FileId>();

        let Some(&receiver_id) = buffer.get(idx) else {
            return Err(FileReceiverError {
                kind: FileReceiverErrorKind::RequestDeserializationReceiverIndexMisformed,
            });
        };
        idx += size_of::<u8>();

        let Some(chunk_size_bytes_ref) = buffer.get(idx..idx + size_of::<u16>()) else {
            return Err(FileReceiverError {
                kind: FileReceiverErrorKind::RequestDeserializationChunkSizeMisformed,
            });
        };
        let chunk_size_bytes: [u8; 2] = [chunk_size_bytes_ref[0], chunk_size_bytes_ref[1]];
        let chunk_size = u16::from_le_bytes(chunk_size_bytes);
        idx += size_of::<u16>();

        let Some(&senders_length) = buffer.get(idx) else {
            return Err(FileReceiverError {
                kind: FileReceiverErrorKind::RequestDeserializationSendersLengthMisformed,
            });
        };
        idx += size_of::<u8>();

        let mut senders: Vec<u128> = vec![];
        for _ in 0..senders_length {
            let Some(sender_bytes_ref) = buffer.get(idx..idx + size_of::<u128>()) else {
                return Err(FileReceiverError {
                    kind: FileReceiverErrorKind::RequestDeserializationSendersMisformed,
                });
            };
            let mut sender_bytes = [0u8; 16];
            for (i, byte) in sender_bytes_ref.iter().enumerate() {
                sender_bytes[i] = *byte;
            }
            senders.push(u128::from_le_bytes(sender_bytes));
            idx += size_of::<u128>();
        }

        let Some(&receivers_length) = buffer.get(idx) else {
            return Err(FileReceiverError {
                kind: FileReceiverErrorKind::RequestDeserializationReceiversLengthMisformed,
            });
        };
        idx += size_of::<u8>();

        let mut receivers: Vec<u128> = vec![];
        for _ in 0..receivers_length {
            let Some(receiver_bytes_ref) = buffer.get(idx..idx + size_of::<u128>()) else {
                return Err(FileReceiverError {
                    kind: FileReceiverErrorKind::RequestDeserializationReceiversMisformed,
                });
            };
            let mut receiver_bytes = [0u8; 16];
            for (i, byte) in receiver_bytes_ref.iter().enumerate() {
                receiver_bytes[i] = *byte;
            }
            receivers.push(u128::from_le_bytes(receiver_bytes));
            idx += size_of::<u128>();
        }

        let mut file_size_bytes = [0u8; size_of::<u64>()];
        let Some(file_size_bytes_ref) = buffer.get(idx..idx + size_of::<u64>()) else {
            return Err(FileReceiverError {
                kind: FileReceiverErrorKind::RequestDeserializationReceiversMisformed,
            });
        };
        for i in 0..file_size_bytes.len() {
            file_size_bytes[i] = file_size_bytes_ref[i];
        }
        let file_size = u64::from_le_bytes(file_size_bytes);
        idx += size_of::<u64>();

        let Some(&file_name_length) = buffer.get(idx) else {
            return Err(FileReceiverError {
                kind: FileReceiverErrorKind::RequestDeserializationFileNameLengthMisformed,
            });
        };
        idx += size_of::<u8>();

        let Some(file_name_bytes) = buffer.get(idx..idx + file_name_length as usize) else {
            return Err(FileReceiverError {
                kind: FileReceiverErrorKind::RequestDeserializationFileNameMisformed,
            });
        };
        let Ok(file_name_str_ref) = str::from_utf8(file_name_bytes) else {
            return Err(FileReceiverError {
                kind: FileReceiverErrorKind::RequestDeserializationFileNameMisformed,
            });
        };
        idx += file_name_length as usize;

        let Some(file_hash_tree_length_bytes) = buffer.get(idx..idx + size_of::<u16>()) else {
            return Err(FileReceiverError {
                kind: FileReceiverErrorKind::RequestDeserializationFileHashTreeLengthMisformed,
            });
        };
        let file_hash_tree_length = u16::from_le_bytes([
            file_hash_tree_length_bytes[0],
            file_hash_tree_length_bytes[1],
        ]);
        idx += size_of::<u16>();

        let mut file_hash_tree: Vec<H256> = vec![];
        for _ in 0..file_hash_tree_length {
            let Some(file_hash_bytes) = buffer.get(idx..idx + size_of::<H256>()) else {
                return Err(FileReceiverError {
                    kind: FileReceiverErrorKind::RequestDeserializationFileHashTreeMisformed,
                });
            };
            let mut file_hash: H256 = [0u8; 32];
            for i in 0..file_hash.len() {
                file_hash[i] = file_hash_bytes[i];
            }
            file_hash_tree.push(file_hash);
            idx += size_of::<H256>();
        }

        Ok(FileReceiverRequest {
            session_id,
            file_id,
            receiver_id,
            chunk_size,
            senders_length,
            senders: senders.into(),
            receivers_length,
            receivers: receivers.into(),
            file_size,
            file_name_length,
            file_name: file_name_str_ref.into(),
            file_hash_tree_length,
            file_hash_tree: file_hash_tree.into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use core::net::Ipv4Addr;

    use crate::{
        constants::MAX_FILE_HASH_TREE_HEIGHT,
        file::{
            file_chunk::build_file_chunks,
            file_hash_tree::{H256, build_file_hash_tree},
            file_id::{FileId, build_file_id},
        },
        payload::file_receiver::FileReceiverRequest,
        session::session_id::{SessionId, build_session_id},
        traits::ByteSerializable,
    };

    #[test]
    fn test_file_receiver_request_new_ok() {
        let timestamp = 123456789u64;
        let file_name = "MyFileName.txt";
        let file_data = "My file's data is this text.";
        let file_id = build_file_id(file_name, file_data.as_bytes());
        let chunk_size = 2u16; // 2 bytes chunk size
        let session_id = build_session_id(file_id, chunk_size, timestamp);
        let receiver_id = 250u8;
        let senders = [Ipv4Addr::new(192, 181, 1, 100).to_ipv6_mapped().to_bits()];
        let receivers = [
            Ipv4Addr::new(192, 181, 1, 125).to_ipv6_mapped().to_bits(),
            Ipv4Addr::new(192, 181, 1, 175).to_ipv6_mapped().to_bits(),
        ];
        let file_chunks = build_file_chunks(file_data.as_bytes(), chunk_size);
        let file_hash_tree = build_file_hash_tree(&file_chunks, MAX_FILE_HASH_TREE_HEIGHT).unwrap();
        // sanity check for file hash tree
        assert_eq!(file_chunks.len(), 14);
        assert_eq!(file_hash_tree.len(), 31); // trees for chunk amounts that are not a power of 2 are padded

        let mut request = FileReceiverRequest::new(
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
        request.receiver_id = receiver_id;

        assert_eq!(request.session_id, session_id);
        assert_eq!(request.file_id, file_id);
        assert_eq!(request.receiver_id, receiver_id);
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

    #[test]
    fn test_file_receiver_request_serialized_size_ok() {
        let timestamp = 123456789u64;
        let file_name = "MyFileName.txt";
        let file_data = "My file's data is this text.";
        let file_id = build_file_id(file_name, file_data.as_bytes());
        let chunk_size = 2u16;
        let session_id = build_session_id(file_id, chunk_size, timestamp);
        let receiver_id = 33u8;
        let senders = [Ipv4Addr::new(192, 181, 1, 100).to_ipv6_mapped().to_bits()];
        let receivers = [
            Ipv4Addr::new(192, 181, 1, 125).to_ipv6_mapped().to_bits(),
            Ipv4Addr::new(192, 181, 1, 175).to_ipv6_mapped().to_bits(),
        ];
        let file_chunks = build_file_chunks(file_data.as_bytes(), chunk_size);
        let file_hash_tree = build_file_hash_tree(&file_chunks, MAX_FILE_HASH_TREE_HEIGHT).unwrap();
        let mut request = FileReceiverRequest::new(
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
        request.receiver_id = receiver_id;

        let size = size_of::<SessionId>()
            + size_of::<FileId>()
            + size_of::<u8>()
            + size_of::<u16>()
            + size_of::<u8>()
            + (size_of::<u128>() * senders.len())
            + size_of::<u8>()
            + (size_of::<u128>() * receivers.len())
            + size_of::<u64>()
            + size_of::<u8>()
            + file_name.len()
            + size_of::<u16>()
            + (size_of::<H256>() * file_hash_tree.len());

        let serialized_size = request.size_in_bytes();
        assert_eq!(serialized_size, size);
    }

    #[test]
    fn test_file_receiver_request_serialize_ok() {} // TODO

    #[test]
    fn test_file_receiver_request_deserialize_ok() {} // TODO

    #[test]
    fn test_file_receiver_request_serialize_and_deserialize_ok() {
        let timestamp = 123456789u64;
        let file_name = "MyFileName.txt";
        let file_data = "My file's data is this text.";
        let file_id = build_file_id(file_name, file_data.as_bytes());
        let chunk_size = 2u16;
        let session_id = build_session_id(file_id, chunk_size, timestamp);
        let receiver_id = 222u8;
        let senders = [Ipv4Addr::new(192, 181, 1, 100).to_ipv6_mapped().to_bits()];
        let receivers = [
            Ipv4Addr::new(192, 181, 1, 125).to_ipv6_mapped().to_bits(),
            Ipv4Addr::new(192, 181, 1, 175).to_ipv6_mapped().to_bits(),
        ];
        let file_chunks = build_file_chunks(file_data.as_bytes(), chunk_size);
        let file_hash_tree = build_file_hash_tree(&file_chunks, MAX_FILE_HASH_TREE_HEIGHT).unwrap();
        let mut request = FileReceiverRequest::new(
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
        request.receiver_id = receiver_id;

        let mut buffer = vec![0u8; request.size_in_bytes()];
        assert!(request.to_bytes_buffer(&mut buffer).is_ok());

        let deserialized = FileReceiverRequest::from_bytes(&buffer).unwrap();

        assert_eq!(deserialized.session_id, session_id);
        assert_eq!(deserialized.file_id, file_id);
        assert_eq!(deserialized.receiver_id, receiver_id);
        assert_eq!(deserialized.chunk_size, chunk_size);
        assert_eq!(deserialized.senders_length, senders.len() as u8);
        assert_eq!(deserialized.senders, senders.into());
        assert_eq!(deserialized.receivers_length, receivers.len() as u8);
        assert_eq!(deserialized.receivers, receivers.into());
        assert_eq!(deserialized.file_size, file_data.len() as u64);
        assert_eq!(deserialized.file_name_length, file_name.len() as u8);
        assert_eq!(deserialized.file_name, file_name.into());
        assert_eq!(
            deserialized.file_hash_tree_length,
            file_hash_tree.len() as u16
        );
        assert_eq!(deserialized.file_hash_tree, file_hash_tree);
    }
}
