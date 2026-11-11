use crc::Crc;

use crate::{
    constants::CRC_32_ALGORIHM,
    payload::{
        chunk_transfer::{ChunkTransferError, ChunkTransferRequest, ChunkTransferResponse},
        file_query::{FileQueryError, FileQueryRequest, FileQueryResponse},
        file_receiver::{FileReceiverError, FileReceiverRequest},
        file_sender::{FileSenderError, FileSenderRequest},
    },
    traits::ByteSerializable,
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
    FileQueryResponseDeniedUnknown = 013,
    FileQueryResponseDeniedTooManyResults = 014,

    // file sender
    FileSenderRequest(FileSenderRequest) = 021,
    FileSenderResponseOk = 022,
    FileSenderResponseDeniedUnknown = 023,

    // file receiver
    FileReceiverRequest(FileReceiverRequest) = 031,
    FileReceiverResponseOk = 032,
    FileReceiverResponseDeniedUnknown = 033,

    // chunk transfer
    ChunkTransferRequest(ChunkTransferRequest) = 041,
    ChunkTransferResponseOk(ChunkTransferResponse) = 042,
    ChunkTransferResponseDeniedUnknown = 043,
}

impl Payload {
    pub fn from_code(value: u8, buffer: &[u8]) -> Result<Self, PayloadError> {
        Ok(match value {
            001 => Payload::Ack,
            002 => Payload::Nack,
            011 => Payload::FileQueryRequest(FileQueryRequest::deserialize(buffer)?),
            012 => Payload::FileQueryResponseOk(FileQueryResponse::deserialize(buffer)?),
            013 => Payload::FileQueryResponseDeniedUnknown,
            014 => Payload::FileQueryResponseDeniedTooManyResults,
            021 => Payload::FileSenderRequest(FileSenderRequest::deserialize(buffer)?),
            022 => Payload::FileSenderResponseOk,
            023 => Payload::FileSenderResponseDeniedUnknown,
            031 => Payload::FileReceiverRequest(FileReceiverRequest::deserialize(buffer)?),
            032 => Payload::FileReceiverResponseOk,
            033 => Payload::FileReceiverResponseDeniedUnknown,
            041 => Payload::ChunkTransferRequest(ChunkTransferRequest::deserialize(buffer)?),
            042 => Payload::ChunkTransferResponseOk(ChunkTransferResponse::deserialize(buffer)?),
            043 => Payload::ChunkTransferResponseDeniedUnknown,
            _ => return Err(PayloadError::UnknownPayloadCode(value)),
        })
    }

    pub fn does_code_imply_content(value: u8) -> Result<bool, PayloadError> {
        Ok(match value {
            001 => false,
            002 => false,
            011 => true,
            012 => true,
            013 => false,
            014 => false,
            021 => true,
            022 => false,
            023 => false,
            031 => true,
            032 => false,
            033 => false,
            041 => true,
            042 => true,
            043 => false,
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
            Payload::FileQueryResponseDeniedUnknown => 013,
            Payload::FileQueryResponseDeniedTooManyResults => 014,
            Payload::FileSenderRequest(_) => 021,
            Payload::FileSenderResponseOk => 022,
            Payload::FileSenderResponseDeniedUnknown => 023,
            Payload::FileReceiverRequest(_) => 031,
            Payload::FileReceiverResponseOk => 032,
            Payload::FileReceiverResponseDeniedUnknown => 033,
            Payload::ChunkTransferRequest(_) => 041,
            Payload::ChunkTransferResponseOk(_) => 042,
            Payload::ChunkTransferResponseDeniedUnknown => 043,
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

// TODO: add tests
#[cfg(test)]
mod tests {}
