use core::fmt::Display;

mod file_query_request;
pub use self::file_query_request::FileQueryRequest;

mod file_query_result;
pub use self::file_query_result::FileQueryResult;

mod file_query_response;
pub use self::file_query_response::FileQueryResponse;

pub type QueryId = [u8; 32];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum FileQueryErrorKind {
    RequestConstruction,
    RequestFileTypeUnknown,
    RequestFileNameParamTooLong,
    SerializationBufferTooSmall,
    RequestDeserializationBufferTooSmall,
    RequestDeserializationBufferMisformed,
    RequestDeserializationFileTypeMisformed,
    RequestDeserializationFileNameLengthMisformed,
    RequestDeserializationFileNameLengthWrong,
    RequestDeserializationFileNameInvalidUtf8,
    ResultFileNameTooLong,
    ResultFileSizeTooBig,
    ResultFileTypeUnknown,
    ResultDeserializationBufferWrongLength,
    ResultDeserializationBufferMisformed,
    ResultDeserializationFileIdMisformed,
    ResultDeserializationFileTypeMisformed,
    ResultDeserializationFileSizeMisformed,
    ResultDeserializationFileNameLengthMisformed,
    ResultDeserializationFileNameMisformed,
    ResultDeserializationFileNameInvalidUtf8,
}

#[derive(Debug)]
pub struct FileQueryError {
    pub kind: FileQueryErrorKind,
}

impl Display for FileQueryError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "File Query Error: {:?}", self.kind) // :? means print using the Debug trait
    }
}
