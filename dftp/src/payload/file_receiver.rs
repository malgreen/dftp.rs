mod file_receiver_request;
use core::fmt::Display;

pub use self::file_receiver_request::FileReceiverRequest;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum FileReceiverErrorKind {
    RequestConstruction,
    RequestNotEnoughSenders,
    RequestTooManySenders,
    RequestNotEnoughReceivers,
    RequestTooManyReceivers,
    RequestFileNameTooShort,
    RequestFileHashTreeTooManyNodes,
    RequestSerializationBufferWrongLength,
    RequestDeserializationSessionIdMisformed,
    RequestDeserializationFileIdMisformed,
    RequestDeserializationChunkSizeMisformed,
    RequestDeserializationSendersLengthMisformed,
    RequestDeserializationSendersMisformed,
    RequestDeserializationReceiversLengthMisformed,
    RequestDeserializationReceiversMisformed,
    RequestDeserializationFileSizeMisformed,
    RequestDeserializationFileNameLengthMisformed,
    RequestDeserializationFileNameMisformed,
    RequestDeserializationFileNameInvalidUtf8,
    RequestDeserializationFileHashTreeLengthMisformed,
    RequestDeserializationFileHashTreeMisformed,
    RequestDeserializationReceiverIndexMisformed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileReceiverError {
    pub kind: FileReceiverErrorKind,
}

impl Display for FileReceiverError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "File Receiver Error: {:?}", self.kind)
    }
}
