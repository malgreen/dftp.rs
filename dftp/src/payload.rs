use crate::{
    payload::{
        chunk_transfer::{ChunkTransferRequest, ChunkTransferResponse},
        file_query::{FileQueryRequest, FileQueryResponse},
        file_receiver::FileReceiverRequest,
        file_sender::FileSenderRequest,
    },
    traits::ByteSerializable,
};

pub mod chunk_transfer;
pub mod file_query;
pub mod file_receiver;
pub mod file_sender;

// pub type Payload = [u8];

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
    fn from_code(value: u8, buffer: &[u8]) -> Result<Self, ()> {
        match value {
            001 => Payload::Ack,
            002 => Payload::Nack,
            011 => Payload::FileQueryRequest(
                FileQueryRequest::deserialize(buffer).map_err(),
            ),
            012 => Payload::FileQueryResponseOk(_),
            013 => Payload::FileQueryResponseDeniedUnknown,
            014 => Payload::FileQueryResponseDeniedTooManyResults,
            021 => Payload::FileSenderRequest(_),
            022 => Payload::FileSenderResponseOk,
            023 => Payload::FileSenderResponseDeniedUnknown,
            031 => Payload::FileReceiverRequest(_),
            032 => Payload::FileReceiverResponseOk,
            033 => Payload::FileReceiverResponseDeniedUnknown,
            041 => Payload::ChunkTransferRequest(_),
            042 => Payload::ChunkTransferResponseOk(_),
            043 => Payload::ChunkTransferResponseDeniedUnknown,
        }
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

#[cfg(test)]
mod tests {}
