mod file_sender_request;
use core::fmt::Display;

pub use self::file_sender_request::FileSenderRequest;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum FileSenderErrorKind {
    RequestConstruction,
    RequestNotEnoughSenders,
    RequestTooManySenders,
    RequestNotEnoughReceivers,
    RequestTooManyReceivers,
    RequestSerializationBufferWrongLength,
    RequestDeserializationSessionIdMisformed,
    RequestDeserializationFileIdMisformed,
    RequestDeserializationChunkSizeMisformed,
    RequestDeserializationSendersLengthMisformed,
    RequestDeserializationSendersMisformed,
    RequestDeserializationReceiversLengthMisformed,
    RequestDeserializationReceiversMisformed,
    RequestDeserializationSenderIndexMisformed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileSenderError {
    pub kind: FileSenderErrorKind,
}

impl Display for FileSenderError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "File Sender Error: {:?}", self.kind)
    }
}
