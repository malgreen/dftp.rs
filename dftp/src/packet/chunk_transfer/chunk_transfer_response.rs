use alloc::boxed::Box;

use crate::{
    constants::MAX_CHUNK_SIZE,
    packet::chunk_transfer::{ChunkTransferError, ChunkTransferErrorKind},
    session::session_id::SessionId,
};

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
