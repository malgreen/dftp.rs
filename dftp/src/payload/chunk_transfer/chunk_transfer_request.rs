use alloc::{boxed::Box, vec::Vec};

use crate::{
    constants::MAX_CHUNK_INDICES_PER_REQUEST,
    payload::chunk_transfer::{
        ChunkTransferError,
        ChunkTransferErrorKind::{self, RequestTooManyChunkIndices},
    },
    session::session_id::SessionId,
    traits::ByteSerializable,
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone)]
pub struct ChunkTransferRequest {
    pub session_id: SessionId,
    pub chunk_indices_length: u16,
    pub chunk_indices: Box<[u64]>,
}

impl ChunkTransferRequest {
    pub fn new(
        session_id: SessionId,
        chunk_indices: &[u64],
    ) -> Result<ChunkTransferRequest, ChunkTransferError> {
        if chunk_indices.len() > MAX_CHUNK_INDICES_PER_REQUEST {
            return Err(ChunkTransferError {
                kind: RequestTooManyChunkIndices,
            });
        }

        Ok(ChunkTransferRequest {
            session_id: session_id,
            chunk_indices_length: chunk_indices.len() as u16,
            chunk_indices: chunk_indices.into(),
        })
    }
}

impl ByteSerializable<ChunkTransferRequest, ChunkTransferError> for ChunkTransferRequest {
    fn size_in_bytes(&self) -> usize {
        size_of::<SessionId>()
            + size_of::<u16>()
            + (size_of::<u64>() * self.chunk_indices_length as usize)
    }

    fn to_bytes_buffer(&self, buffer: &mut [u8]) -> Result<(), ChunkTransferError> {
        if buffer.len() != self.size_in_bytes() {
            return Err(ChunkTransferError {
                kind: ChunkTransferErrorKind::SerializationBufferWrongLength,
            });
        }

        let mut idx = 0;

        for byte in self.session_id {
            buffer[idx] = byte;
            idx += 1;
        }

        for byte in self.chunk_indices_length.to_le_bytes() {
            buffer[idx] = byte;
            idx += 1;
        }

        for index in &self.chunk_indices {
            for byte in index.to_le_bytes() {
                buffer[idx] = byte;
                idx += 1;
            }
        }

        Ok(())
    }

    fn from_bytes(buffer: &[u8]) -> Result<ChunkTransferRequest, ChunkTransferError> {
        let mut idx = 0;

        let mut session_id: SessionId = [0u8; size_of::<SessionId>()];
        let Some(session_id_bytes) = buffer.get(idx..idx + size_of::<SessionId>()) else {
            return Err(ChunkTransferError {
                kind: ChunkTransferErrorKind::RequestDeserializationSessionIdMisformed,
            });
        };
        for (i, byte) in session_id_bytes.iter().enumerate() {
            session_id[i] = *byte;
        }
        idx += size_of::<SessionId>();

        let Some(chunk_indices_length_bytes) = buffer.get(idx..idx + size_of::<u16>()) else {
            return Err(ChunkTransferError {
                kind: ChunkTransferErrorKind::RequestDeserializationChunkIndicesLengthMisformed,
            });
        };
        let chunk_indices_length =
            u16::from_le_bytes([chunk_indices_length_bytes[0], chunk_indices_length_bytes[1]]);
        idx += size_of::<u16>();

        let mut chunk_indices: Vec<u64> = vec![];
        for _ in 0..chunk_indices_length {
            let Some(chunk_index_bytes_ref) = buffer.get(idx..idx + size_of::<u64>()) else {
                return Err(ChunkTransferError {
                    kind: ChunkTransferErrorKind::RequestDeserializationChunkIndicesMisformed,
                });
            };
            let mut chunk_index_bytes = [0u8; size_of::<u64>()];
            for (i, &byte) in chunk_index_bytes_ref.iter().enumerate() {
                chunk_index_bytes[i] = byte;
            }

            chunk_indices.push(u64::from_le_bytes(chunk_index_bytes));
            idx += size_of::<u64>();
        }

        Ok(ChunkTransferRequest {
            session_id,
            chunk_indices_length: chunk_indices_length,
            chunk_indices: chunk_indices.into_boxed_slice(),
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        file::file_id::build_file_id,
        payload::chunk_transfer::ChunkTransferRequest,
        session::session_id::{SessionId, build_session_id},
        traits::ByteSerializable,
    };

    #[test]
    fn test_chunk_transfer_request_new_ok() {
        let timestamp = 123456789u64;
        let file_name = "MyFileName.txt";
        let file_data = "My file's data is this text.";
        let file_id = build_file_id(file_name, file_data.as_bytes());
        let chunk_size = 2u16;
        let session_id = build_session_id(file_id, chunk_size, timestamp);
        let chunk_indices = vec![123123u64, 0u64];

        let request = ChunkTransferRequest::new(session_id, &chunk_indices).unwrap();
        assert_eq!(request.session_id, session_id);
        assert_eq!(request.chunk_indices_length, chunk_indices.len() as u16);
        assert_eq!(request.chunk_indices[0], chunk_indices[0]);
        assert_eq!(request.chunk_indices[1], chunk_indices[1]);
    }

    #[test]
    fn test_chunk_transfer_request_serialized_size_ok() {
        let timestamp = 123456789u64;
        let file_name = "MyFileName.txt";
        let file_data = "My file's data is this text.";
        let file_id = build_file_id(file_name, file_data.as_bytes());
        let chunk_size = 2u16;
        let session_id = build_session_id(file_id, chunk_size, timestamp);
        let chunk_indices = vec![123123u64, 0u64];
        let request = ChunkTransferRequest::new(session_id, &chunk_indices).unwrap();

        let size =
            size_of::<SessionId>() + size_of::<u16>() + (chunk_indices.len() * size_of::<u64>());

        assert_eq!(request.size_in_bytes(), size);
    }

    #[test]
    fn test_chunk_transfer_request_serialize_ok() {}

    #[test]
    fn test_chunk_transfer_request_deserialize_ok() {}

    #[test]
    fn test_chunk_transfer_request_serialize_and_deserialize_ok() {
        let timestamp = 123456789u64;
        let file_name = "MyFileName.txt";
        let file_data = "My file's data is this text.";
        let file_id = build_file_id(file_name, file_data.as_bytes());
        let chunk_size = 2u16;
        let session_id = build_session_id(file_id, chunk_size, timestamp);
        let chunk_indices = vec![123123u64, 0u64];

        let request = ChunkTransferRequest::new(session_id, &chunk_indices).unwrap();
        let mut buffer = vec![0u8; request.size_in_bytes()];

        assert!(request.to_bytes_buffer(&mut buffer).is_ok());

        let deserialized = ChunkTransferRequest::from_bytes(&buffer).unwrap();

        assert_eq!(deserialized.session_id, session_id);
        assert_eq!(
            deserialized.chunk_indices_length,
            chunk_indices.len() as u16
        );
        for i in 0..chunk_indices.len() {
            assert_eq!(deserialized.chunk_indices[i], chunk_indices[i]);
        }
    }
}
