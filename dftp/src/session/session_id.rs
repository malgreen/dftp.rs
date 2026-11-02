use sha2::{Digest, Sha256};

use crate::file::file_id::FileId;

pub type SessionId = [u8; 32];

pub fn build_session_id(file_id: FileId, chunk_size: u16, timestamp: u64) -> SessionId {
    let mut hasher = Sha256::new();

    hasher.update(file_id);
    hasher.update(chunk_size.to_le_bytes());
    hasher.update(timestamp.to_le_bytes());

    hasher.finalize().into()
}

// TODO: tests
