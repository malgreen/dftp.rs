use alloc::boxed::Box;

use crate::{
    constants::MAX_CHUNK_INDICES_PER_REQUEST,
    packet::chunk_transfer::{
        ChunkTransferError, ChunkTransferErrorKind::RequestTooManyChunkIndices,
    },
    session::{self, session_id::SessionId},
};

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
