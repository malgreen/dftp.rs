use alloc::boxed::Box;
use alloc::vec::Vec;

use crate::{
    constants::MAX_CHUNK_SIZE,
    payload::chunk_transfer::{
        ChunkTransferError,
        ChunkTransferErrorKind::{self},
    },
    session::session_id::SessionId,
    traits::ByteSerializable,
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone)]
pub struct ChunkTransferResponse {
    pub session_id: SessionId,
    pub chunk_index: u64,
    pub chunk_data_length: u16,
    pub chunk_data: Box<[u8]>,
}

impl ChunkTransferResponse {
    pub fn new(
        session_id: SessionId,
        chunk_index: u64,
        chunk_data: &[u8],
    ) -> Result<ChunkTransferResponse, ChunkTransferError> {
        if chunk_data.len() > MAX_CHUNK_SIZE {
            return Err(ChunkTransferError {
                kind: ChunkTransferErrorKind::ResponseChunkTooBig,
            });
        }

        Ok(ChunkTransferResponse {
            session_id,
            chunk_index,
            chunk_data_length: chunk_data.len() as u16,
            chunk_data: chunk_data.into(),
        })
    }
}

impl ByteSerializable<ChunkTransferResponse, ChunkTransferError> for ChunkTransferResponse {
    fn size_in_bytes(&self) -> usize {
        size_of::<SessionId>()
            + size_of::<u64>()
            + size_of::<u16>()
            + (size_of::<u8>() * self.chunk_data_length as usize)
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

        for byte in self.chunk_index.to_le_bytes() {
            buffer[idx] = byte;
            idx += 1;
        }

        for byte in self.chunk_data_length.to_le_bytes() {
            buffer[idx] = byte;
            idx += 1;
        }

        for byte in &self.chunk_data {
            buffer[idx] = *byte;
            idx += 1;
        }

        Ok(())
    }

    fn from_bytes(buffer: &[u8]) -> Result<ChunkTransferResponse, ChunkTransferError> {
        let mut idx = 0;

        let mut session_id: SessionId = [0u8; size_of::<SessionId>()];
        let Some(session_id_bytes) = buffer.get(idx..idx + size_of::<SessionId>()) else {
            return Err(ChunkTransferError {
                kind: ChunkTransferErrorKind::ResponseDeserializationSessionIdMisformed,
            });
        };
        for (i, byte) in session_id_bytes.iter().enumerate() {
            session_id[i] = *byte;
        }
        idx += size_of::<SessionId>();

        let mut chunk_index_bytes = [0u8; size_of::<u64>()];
        let Some(chunk_index_bytes_ref) = buffer.get(idx..idx + size_of::<u64>()) else {
            return Err(ChunkTransferError {
                kind: ChunkTransferErrorKind::ResponseDeserializationChunkIndexMisformed,
            });
        };
        for i in 0..chunk_index_bytes.len() {
            chunk_index_bytes[i] = chunk_index_bytes_ref[i];
        }
        let chunk_index = u64::from_le_bytes(chunk_index_bytes);
        idx += size_of::<u64>();

        let mut chunk_data_length_bytes = [0u8; size_of::<u16>()];
        let Some(chunk_data_length_bytes_ref) = buffer.get(idx..idx + size_of::<u16>()) else {
            return Err(ChunkTransferError {
                kind: ChunkTransferErrorKind::ResponseDeserializationChunkDataLengthMisformed,
            });
        };
        for i in 0..chunk_data_length_bytes.len() {
            chunk_data_length_bytes[i] = chunk_data_length_bytes_ref[i];
        }
        let chunk_data_length = u16::from_le_bytes(chunk_data_length_bytes);
        idx += size_of::<u16>();

        let mut chunk_data: Vec<u8> = vec![0u8; chunk_data_length as usize];
        for i in 0..chunk_data.len() {
            let Some(&byte) = buffer.get(idx) else {
                return Err(ChunkTransferError {
                    kind: ChunkTransferErrorKind::ResponseDeserializationChunkDataMisformed,
                });
            };
            chunk_data[i] = byte;
            idx += 1;
        }

        Ok(ChunkTransferResponse {
            session_id,
            chunk_index: chunk_index,
            chunk_data_length: chunk_data_length,
            chunk_data: chunk_data.into_boxed_slice(),
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        file::{file_chunk::build_file_chunks, file_id::build_file_id},
        payload::chunk_transfer::ChunkTransferResponse,
        session::session_id::{SessionId, build_session_id},
        traits::ByteSerializable,
    };

    #[test]
    fn test_chunk_transfer_response_new_ok() {
        let timestamp = 123456789u64;
        let file_name = "MyFileName.txt";
        let file_data = "My file's data is this text.";
        let file_id = build_file_id(file_name, file_data.as_bytes());
        let chunk_size = 2u16;
        let session_id = build_session_id(file_id, chunk_size, timestamp);
        let chunk_indices = vec![11u64, 0u64];
        let file_chunks = build_file_chunks(file_data.as_bytes(), chunk_size);

        // sanity check
        assert_eq!(file_chunks.len(), 14);

        let response =
            ChunkTransferResponse::new(session_id, chunk_indices[0], &file_chunks[1]).unwrap();

        assert_eq!(response.session_id, session_id);
        assert_eq!(response.chunk_index, chunk_indices[0]);
        assert_eq!(response.chunk_data_length, file_chunks[1].len() as u16);
        for i in 0..response.chunk_data_length as usize {
            assert_eq!(response.chunk_data[i], file_chunks[1][i]);
        }
    }

    #[test]
    fn test_chunk_transfer_response_serialized_size_ok() {
        let timestamp = 123456789u64;
        let file_name = "MyFileName.txt";
        let file_data = "My file's data is this text.";
        let file_id = build_file_id(file_name, file_data.as_bytes());
        let chunk_size = 2u16;
        let session_id = build_session_id(file_id, chunk_size, timestamp);
        let chunk_indices = vec![11u64, 0u64];
        let file_chunks = build_file_chunks(file_data.as_bytes(), chunk_size);

        // sanity check
        assert_eq!(file_chunks.len(), 14);

        let response =
            ChunkTransferResponse::new(session_id, chunk_indices[0], &file_chunks[1]).unwrap();

        let size =
            size_of::<SessionId>() + size_of::<u64>() + size_of::<u16>() + file_chunks[1].len();

        assert_eq!(response.size_in_bytes(), size);
    }

    #[test]
    fn test_chunk_transfer_response_serialize_ok() {}

    #[test]
    fn test_chunk_transfer_response_deserialize_ok() {}

    #[test]
    fn test_chunk_transfer_response_serialize_and_deserialize_ok() {
        let timestamp = 123456789u64;
        let file_name = "MyFileName.txt";
        let file_data = "My file's data is this text.";
        let file_id = build_file_id(file_name, file_data.as_bytes());
        let chunk_size = 2u16;
        let session_id = build_session_id(file_id, chunk_size, timestamp);
        let chunk_indices = vec![11u64, 0u64];
        let file_chunks = build_file_chunks(file_data.as_bytes(), chunk_size);
        assert_eq!(file_chunks.len(), 14); // sanity check

        let response =
            ChunkTransferResponse::new(session_id, chunk_indices[0], &file_chunks[1]).unwrap();

        let mut buffer = vec![0u8; response.size_in_bytes()];

        assert!(response.to_bytes_buffer(&mut buffer).is_ok());

        let deserialized = ChunkTransferResponse::from_bytes(&buffer).unwrap();

        assert_eq!(deserialized.session_id, session_id);
        assert_eq!(deserialized.chunk_index, chunk_indices[0]);
        assert_eq!(deserialized.chunk_data_length, file_chunks[1].len() as u16);
        for i in 0..file_chunks[1].len() {
            assert_eq!(deserialized.chunk_data[i], file_chunks[1][i]);
        }
    }
}
