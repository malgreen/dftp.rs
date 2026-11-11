use crate::file::file_type::FileType;
use core::fmt::Display;
use sha2::{Digest, Sha256};

mod file_query_request;
pub use self::file_query_request::FileQueryRequest;

mod file_query_result;
pub use self::file_query_result::FileQueryResult;

mod file_query_response;
pub use self::file_query_response::FileQueryResponse;

pub type QueryId = [u8; 32];
pub fn build_query_id(
    timestamp: u64,
    file_name_parameter: &str,
    file_type_parameter: FileType,
) -> QueryId {
    let mut hasher = Sha256::new();

    hasher.update(timestamp.to_le_bytes());
    hasher.update(file_name_parameter);
    hasher.update([file_type_parameter as u8; 1]);

    hasher.finalize().into()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum FileQueryErrorKind {
    RequestConstruction,
    RequestFileTypeUnknown,
    RequestFileNameParamTooLong,
    SerializationBufferTooSmall,
    SerializationBufferWrongLength,
    RequestDeserializationBufferTooSmall,
    RequestDeserializationBufferMisformed,
    RequestDeserializationQueryIdMisformed,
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
    ResponseTooManyResults,
    ResponseDeserializationQueryIdMisformed,
    ResponseDeserializationQueryResultsLengthMisformed,
    ResponseDeserializationQueryResultsMisformed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileQueryError {
    pub kind: FileQueryErrorKind,
}

impl Display for FileQueryError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "File Query Error: {:?}", self.kind) // :? means print using the Debug trait
    }
}
