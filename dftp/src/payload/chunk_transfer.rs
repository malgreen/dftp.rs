use core::fmt::Display;

mod chunk_transfer_request;
pub use self::chunk_transfer_request::ChunkTransferRequest;

mod chunk_transfer_response;
pub use self::chunk_transfer_response::ChunkTransferResponse;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ChunkTransferErrorKind {
    // general
    SerializationBufferTooSmall,
    SerializationBufferWrongLength,
    DeserializationBufferWrongLength,

    // request-specific
    RequestTooManyChunkIndices,
    RequestDeserializationSessionIdMisformed,
    RequestDeserializationChunkIndicesLengthMisformed,
    RequestDeserializationChunkIndicesMisformed,

    // response-specific
    ResponseChunkTooBig,
    ResponseDeserializationSessionIdMisformed,
    ResponseDeserializationChunkIndexMisformed,
    ResponseDeserializationChunkDataLengthMisformed,
    ResponseDeserializationChunkDataMisformed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunkTransferError {
    pub kind: ChunkTransferErrorKind,
}

impl Display for ChunkTransferError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Chunk Transfer Error: {:?}", self.kind) // :? means print using the Debug trait
    }
}
