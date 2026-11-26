use core::fmt::Display;

use crc::Crc;

use crate::{
    constants::CRC_32_ALGORIHM,
    payload::{
        chunk_transfer::{ChunkTransferError, ChunkTransferRequest, ChunkTransferResponse},
        file_query::{FileQueryError, FileQueryRequest, FileQueryResponse, QueryId},
        file_receiver::{FileReceiverError, FileReceiverRequest},
        file_sender::{FileSenderError, FileSenderRequest},
    },
    session::session_id::SessionId,
    traits::{ByteSerializable, ByteSerializableError},
};

pub mod chunk_transfer;
pub mod file_query;
pub mod file_receiver;
pub mod file_sender;

// GUIDE FOR ADDING PAYLOAD TYPES:
//  1. add to enum Payload
//  2. add to match case in Payload::from_code
//  3. add to match case in u8::from<Payload> impl
#[repr(u8)]
#[derive(Debug)]
pub enum Payload {
    // general
    Ack = 001,
    Nack = 002,

    // file query
    FileQueryRequest(FileQueryRequest) = 011,
    FileQueryResponseOk(FileQueryResponse) = 012,
    FileQueryResponseDeniedUnknown(QueryId) = 013,
    FileQueryResponseDeniedTooManyResults(QueryId) = 014,

    // file sender
    FileSenderRequest(FileSenderRequest) = 021,
    FileSenderResponseOk(SessionId) = 022,
    FileSenderResponseDeniedUnknown(SessionId) = 023,
    FileSenderResponseDeniedUnknownFileId(SessionId) = 024,
    FileSenderResponseDeniedFileHashTreeTooBig(SessionId) = 025,

    // file receiver
    FileReceiverRequest(FileReceiverRequest) = 031,
    FileReceiverResponseOk(SessionId) = 032,
    FileReceiverResponseDeniedUnknown(SessionId) = 033,

    // chunk transfer
    ChunkTransferRequest(ChunkTransferRequest) = 041,
    ChunkTransferResponseOk(ChunkTransferResponse) = 042,
    ChunkTransferResponseDeniedUnknown(SessionId) = 043,
}

impl Payload {
    pub fn from_code(value: u8, buffer: &[u8]) -> Result<Self, PayloadError> {
        Ok(match value {
            001 => Payload::Ack,
            002 => Payload::Nack,
            011 => Payload::FileQueryRequest(FileQueryRequest::from_bytes(buffer)?),
            012 => Payload::FileQueryResponseOk(FileQueryResponse::from_bytes(buffer)?),
            013 => Payload::FileQueryResponseDeniedUnknown(QueryId::from_bytes(buffer)?),
            014 => Payload::FileQueryResponseDeniedTooManyResults(QueryId::from_bytes(buffer)?),
            021 => Payload::FileSenderRequest(FileSenderRequest::from_bytes(buffer)?),
            022 => Payload::FileSenderResponseOk(SessionId::from_bytes(buffer)?),
            023 => Payload::FileSenderResponseDeniedUnknown(SessionId::from_bytes(buffer)?),
            024 => Payload::FileSenderResponseDeniedUnknownFileId(SessionId::from_bytes(buffer)?),
            025 => {
                Payload::FileSenderResponseDeniedFileHashTreeTooBig(SessionId::from_bytes(buffer)?)
            }
            031 => Payload::FileReceiverRequest(FileReceiverRequest::from_bytes(buffer)?),
            032 => Payload::FileReceiverResponseOk(SessionId::from_bytes(buffer)?),
            033 => Payload::FileReceiverResponseDeniedUnknown(SessionId::from_bytes(buffer)?),
            041 => Payload::ChunkTransferRequest(ChunkTransferRequest::from_bytes(buffer)?),
            042 => Payload::ChunkTransferResponseOk(ChunkTransferResponse::from_bytes(buffer)?),
            043 => Payload::ChunkTransferResponseDeniedUnknown(SessionId::from_bytes(buffer)?),
            _ => return Err(PayloadError::UnknownPayloadCode(value)),
        })
    }

    pub fn does_code_imply_content(value: u8) -> Result<bool, PayloadError> {
        Ok(match value {
            001 => false,
            002 => false,
            011 => true,
            012 => true,
            013 => true,
            014 => true,
            021 => true,
            022 => true,
            023 => true,
            024 => true,
            025 => true,
            031 => true,
            032 => true,
            033 => true,
            041 => true,
            042 => true,
            043 => true,
            _ => return Err(PayloadError::UnknownPayloadCode(value)),
        })
    }

    pub fn compute_payload_bytes_checksum(payload_buffer: &[u8]) -> u32 {
        let crc_32 = Crc::<u32>::new(CRC_32_ALGORIHM);
        crc_32.checksum(payload_buffer)
    }
}

impl From<&Payload> for u8 {
    // this is necessary in order to avoid unsafe casting to u8
    fn from(value: &Payload) -> Self {
        match value {
            Payload::Ack => 001,
            Payload::Nack => 002,
            Payload::FileQueryRequest(_) => 011,
            Payload::FileQueryResponseOk(_) => 012,
            Payload::FileQueryResponseDeniedUnknown(_) => 013,
            Payload::FileQueryResponseDeniedTooManyResults(_) => 014,
            Payload::FileSenderRequest(_) => 021,
            Payload::FileSenderResponseOk(_) => 022,
            Payload::FileSenderResponseDeniedUnknown(_) => 023,
            Payload::FileSenderResponseDeniedUnknownFileId(_) => 024,
            Payload::FileSenderResponseDeniedFileHashTreeTooBig(_) => 025,
            Payload::FileReceiverRequest(_) => 031,
            Payload::FileReceiverResponseOk(_) => 032,
            Payload::FileReceiverResponseDeniedUnknown(_) => 033,
            Payload::ChunkTransferRequest(_) => 041,
            Payload::ChunkTransferResponseOk(_) => 042,
            Payload::ChunkTransferResponseDeniedUnknown(_) => 043,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PayloadError {
    UnknownPayloadCode(u8),
    FileQueryError(FileQueryError),
    FileSenderError(FileSenderError),
    FileReceiverError(FileReceiverError),
    ChunkTransferError(ChunkTransferError),
    ByteSerializableError(ByteSerializableError),
}

impl From<FileQueryError> for PayloadError {
    fn from(value: FileQueryError) -> Self {
        PayloadError::FileQueryError(value)
    }
}

impl From<FileSenderError> for PayloadError {
    fn from(value: FileSenderError) -> Self {
        PayloadError::FileSenderError(value)
    }
}

impl From<FileReceiverError> for PayloadError {
    fn from(value: FileReceiverError) -> Self {
        PayloadError::FileReceiverError(value)
    }
}

impl From<ChunkTransferError> for PayloadError {
    fn from(value: ChunkTransferError) -> Self {
        PayloadError::ChunkTransferError(value)
    }
}

impl From<ByteSerializableError> for PayloadError {
    fn from(value: ByteSerializableError) -> Self {
        PayloadError::ByteSerializableError(value)
    }
}

impl Display for Payload {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let name = match self {
            Payload::Ack => "[001] - Positive acknowledgement",
            Payload::Nack => "[002] - Negative acknowledgement",
            Payload::FileQueryRequest(_) => "[011] - File Query Request",
            Payload::FileQueryResponseOk(_) => "[012] - File Query Response - Ok",
            Payload::FileQueryResponseDeniedUnknown(_) => {
                "[013] - File Query Response - Denied - Unknown"
            }
            Payload::FileQueryResponseDeniedTooManyResults(_) => {
                "[014] - File Query Response - Denied - Too many results"
            }
            Payload::FileSenderRequest(_) => "[021] - File Sender Request",
            Payload::FileSenderResponseOk(_) => "[022] - File Sender Response - Ok",
            Payload::FileSenderResponseDeniedUnknown(_) => {
                "[023] - File Sender Response - Denied - Unknown"
            }
            Payload::FileSenderResponseDeniedUnknownFileId(_) => {
                "[024] - File Sender Response - Denied - Unknown File ID"
            }
            Payload::FileSenderResponseDeniedFileHashTreeTooBig(_) => {
                "[025] - File Sender Response - Denied - File Hash Tree too big"
            }
            Payload::FileReceiverRequest(_) => "[031] - File Receiver Request",
            Payload::FileReceiverResponseOk(_) => "[032] - File Receiver Response - OK",
            Payload::FileReceiverResponseDeniedUnknown(_) => {
                "[033] - File Receiver Response - Denied - Unknown"
            }
            Payload::ChunkTransferRequest(_) => "[041] - Chunk Transfer Request",
            Payload::ChunkTransferResponseOk(_) => "[042] - Chunk Transfer Response - Ok",
            Payload::ChunkTransferResponseDeniedUnknown(_) => {
                "[043] - Chunk Transfer Response - Denied - Unknown"
            }
        };

        write!(f, "{name}")
    }
}

// TODO: add tests
#[cfg(test)]
mod tests {}
