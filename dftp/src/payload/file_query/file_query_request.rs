use alloc::{boxed::Box, string::String};

use crate::{
    file::file_type::FileType,
    payload::file_query::{FileQueryError, FileQueryErrorKind, QueryId, build_query_id},
    traits::ByteSerializable,
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone)]
pub struct FileQueryRequest {
    pub query_id: QueryId,
    pub file_type: FileType,
    pub file_name_length: u8,
    pub file_name: Box<str>,
}

impl FileQueryRequest {
    pub fn new(
        timestamp: u64,
        file_type_param: FileType,
        file_name_param: &str,
    ) -> Result<FileQueryRequest, FileQueryError> {
        if file_name_param.len() > u8::MAX as usize {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::RequestFileNameParamTooLong,
            });
        }

        Ok(FileQueryRequest {
            query_id: build_query_id(timestamp, file_name_param, file_type_param),
            file_type: file_type_param,
            file_name_length: file_name_param.len() as u8,
            file_name: file_name_param.into(),
        })
    }
}

impl ByteSerializable<FileQueryRequest, FileQueryError> for FileQueryRequest {
    fn size_in_bytes(&self) -> usize {
        size_of::<QueryId>() + size_of::<u8>() + self.file_name.len() + size_of::<FileType>()
    }

    fn to_bytes_buffer(&self, buffer: &mut [u8]) -> Result<(), FileQueryError> {
        if buffer.len() < self.size_in_bytes() {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::SerializationBufferTooSmall,
            });
        };
        let mut idx = 0;

        for byte in self.query_id {
            buffer[idx] = byte;
            idx += 1;
        }

        buffer[idx] = self.file_type as u8;
        idx += 1;

        buffer[idx] = self.file_name_length;
        idx += 1;

        // note that the str.chars() goes through each byte, not "letter" characters.
        // this is because Rust strings are UTF-8 encoded.
        // see Rust docs for details.
        for char in self.file_name.chars() {
            buffer[idx] = char as u8;
            idx += 1;
        }

        Ok(())
    }

    fn from_bytes(buffer: &[u8]) -> Result<FileQueryRequest, FileQueryError> {
        let mut idx = 0;

        let Some(query_id_bytes) = buffer.get(idx..idx + size_of::<QueryId>()) else {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::RequestDeserializationQueryIdMisformed,
            });
        };
        let mut query_id: QueryId = [0u8; 32];
        for i in 0..query_id_bytes.len() {
            query_id[i] = query_id_bytes[i];
        }
        idx += size_of::<QueryId>();

        let Some(file_type_param_byte) = buffer.get(idx) else {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::RequestDeserializationFileTypeMisformed,
            });
        };
        let Ok(file_type_param) = FileType::try_from(*file_type_param_byte) else {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::RequestFileTypeUnknown,
            });
        };
        idx += 1;

        let Some(file_name_length_param_byte) = buffer.get(idx) else {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::RequestDeserializationFileNameLengthMisformed,
            });
        };
        let file_name_length_param = *file_name_length_param_byte as u8;
        idx += 1;

        let flat_size = size_of::<QueryId>()
            + size_of::<u8>()
            + (file_name_length_param as usize)
            + size_of::<FileType>();
        if buffer.len() != flat_size {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::RequestDeserializationFileNameLengthWrong,
            });
        }

        let Some(file_name_param_bytes) = buffer.get(idx..idx + file_name_length_param as usize)
        else {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::ResultDeserializationFileNameMisformed,
            });
        };

        let Ok(file_name_param_str_ref) = str::from_utf8(file_name_param_bytes) else {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::RequestDeserializationFileNameInvalidUtf8,
            });
        };
        // idx += file_name_param_str_ref.len();

        Ok(FileQueryRequest {
            query_id: query_id,
            file_type: file_type_param,
            file_name_length: file_name_length_param,
            file_name: String::from(file_name_param_str_ref).into_boxed_str(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;

    #[test]
    fn test_file_query_request_new_ok() {
        let timestamp = 123456789u64;
        let file_type_param = FileType::Any;
        let file_name_param = "*MyFileNameParameter*";

        let query_id = build_query_id(timestamp, &file_name_param, file_type_param);

        let request = FileQueryRequest::new(timestamp, file_type_param, file_name_param).unwrap();

        assert_eq!(request.query_id, query_id);
        assert_eq!(request.file_type, file_type_param);
        assert_eq!(request.file_name_length, file_name_param.len() as u8);
        assert_eq!(request.file_name, file_name_param.into());
    }

    #[test]
    fn test_file_query_request_new_err_name_too_long() {
        let timestamp = 123456789u64;
        let file_type_param = FileType::Any;
        let file_name_param = "*MyFileNameParameterThatIs\
        WayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWay\
        WayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWay\
        WayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWay\
        TooLong*";
        assert!(file_name_param.len() > 255);

        let request = FileQueryRequest::new(timestamp, file_type_param, file_name_param);
        assert!(request.is_err());
        assert!(request.unwrap_err().kind == FileQueryErrorKind::RequestFileNameParamTooLong);
    }

    #[test]
    fn test_file_query_request_serialize_ok() {
        let timestamp = 123456789u64;
        let file_type_param = FileType::Any;
        let file_name_param = "*MyFileNameParameter*";

        let request = FileQueryRequest::new(timestamp, file_type_param, file_name_param).unwrap();

        let mut buffer = vec![0u8; request.size_in_bytes()];
        assert!(request.to_bytes_buffer(&mut buffer).is_ok());
        let mut idx = 0;

        let query_id = build_query_id(timestamp, file_name_param, file_type_param);
        assert_eq!(buffer[idx..idx + size_of::<QueryId>()], query_id);
        idx += size_of::<QueryId>();

        assert_eq!(buffer[idx], file_type_param as u8);
        idx += size_of::<FileType>();

        assert_eq!(buffer[idx], file_name_param.len() as u8);
        idx += size_of::<u8>();

        let file_name_param_bytes = file_name_param.as_bytes();
        assert_eq!(
            &buffer[idx..idx + file_name_param.len()],
            file_name_param_bytes
        );
    }

    #[test]
    fn test_file_query_request_serialize_err_buffer_too_small() {
        let timestamp = 123456789u64;
        let file_type_param = FileType::Any;
        let file_name_param = "*MyFileNameParameter*";

        let request = FileQueryRequest::new(timestamp, file_type_param, file_name_param).unwrap();

        let mut buffer = vec![0u8; 1];

        assert_eq!(
            request.to_bytes_buffer(&mut buffer).unwrap_err().kind,
            FileQueryErrorKind::SerializationBufferTooSmall
        );
    }

    #[test]
    fn test_file_query_request_deserialize_ok() {
        let timestamp = 123456789u64;
        let file_type_param = FileType::Any;
        let file_name_param = "*MyFileNameParameter*";

        let query_id = build_query_id(timestamp, file_name_param, file_type_param);

        let mut buffer: Vec<u8> = vec![];

        for byte in query_id {
            buffer.push(byte);
        }
        buffer.push(file_type_param as u8);
        buffer.push(file_name_param.len() as u8);
        for c in file_name_param.chars() {
            buffer.push(c as u8);
        }

        let request = FileQueryRequest::from_bytes(&buffer).unwrap();

        assert_eq!(request.query_id, query_id);
        assert_eq!(request.file_type, file_type_param);
        assert_eq!(request.file_name_length, file_name_param.len() as u8);
        assert_eq!(request.file_name, file_name_param.into());
    }

    #[test]
    fn test_file_query_request_deserialize_err_query_id_misformed() {
        let buffer: Vec<u8> = vec![];
        let request = FileQueryRequest::from_bytes(&buffer);

        assert_eq!(
            request.unwrap_err().kind,
            FileQueryErrorKind::RequestDeserializationQueryIdMisformed
        );
    }

    #[test]
    fn test_file_query_request_deserialize_err_file_type_misformed() {
        let timestamp = 123456789u64;
        let file_type_param = FileType::Any;
        let file_name_param = "*MyFileNameParameter*";

        let query_id = build_query_id(timestamp, file_name_param, file_type_param);

        let mut buffer: Vec<u8> = vec![];

        for byte in query_id {
            buffer.push(byte);
        }

        let request = FileQueryRequest::from_bytes(&buffer);

        assert_eq!(
            request.unwrap_err().kind,
            FileQueryErrorKind::RequestDeserializationFileTypeMisformed
        );
    }

    #[test]
    fn test_file_query_request_deserialize_err_file_type_unknown() {
        let timestamp = 123456789u64;
        let file_type_param = FileType::Any;
        let file_name_param = "*MyFileNameParameter*";

        let query_id = build_query_id(timestamp, file_name_param, file_type_param);

        let mut buffer: Vec<u8> = vec![];

        for byte in query_id {
            buffer.push(byte);
        }

        buffer.push(u8::MAX);

        let request = FileQueryRequest::from_bytes(&buffer);

        assert_eq!(
            request.unwrap_err().kind,
            FileQueryErrorKind::RequestFileTypeUnknown
        );
    }

    #[test]
    fn test_file_query_request_deserialize_err_file_name_length_misformed() {
        let timestamp = 123456789u64;
        let file_type_param = FileType::Any;
        let file_name_param = "*MyFileNameParameter*";

        let query_id = build_query_id(timestamp, file_name_param, file_type_param);

        let mut buffer: Vec<u8> = vec![];

        for byte in query_id {
            buffer.push(byte);
        }

        buffer.push(file_type_param as u8);

        let request = FileQueryRequest::from_bytes(&buffer);

        assert_eq!(
            request.unwrap_err().kind,
            FileQueryErrorKind::RequestDeserializationFileNameLengthMisformed
        );
    }

    #[test]
    fn test_file_query_request_deserialize_err_file_name_length_wrong() {
        let timestamp = 123456789u64;
        let file_type_param = FileType::Any;
        let file_name_param = "*MyFileNameParameter*";

        let query_id = build_query_id(timestamp, file_name_param, file_type_param);

        let mut buffer: Vec<u8> = vec![];

        for byte in query_id {
            buffer.push(byte);
        }
        buffer.push(file_type_param as u8);
        buffer.push(1); // file name param length should be here

        let request = FileQueryRequest::from_bytes(&buffer);

        assert_eq!(
            request.unwrap_err().kind,
            FileQueryErrorKind::RequestDeserializationFileNameLengthWrong
        );
    }

    #[test]
    fn test_file_query_request_serialize_and_deserialize_ok() {
        // i.e. an integration test
        let timestamp = 123456789u64;
        let file_type = FileType::Any;
        let file_name = String::from("AnotherFileNameParameter*");
        let request = FileQueryRequest::new(timestamp, file_type, &file_name).unwrap();

        let mut serialized: Vec<u8> = vec![0u8; request.size_in_bytes()];
        request.to_bytes_buffer(&mut serialized).unwrap();

        let deserialized = FileQueryRequest::from_bytes(&serialized).unwrap();
        let file_id = build_query_id(timestamp, &file_name, file_type);
        assert_eq!(deserialized.query_id, file_id);
        assert_eq!(deserialized.file_type, file_type);
        assert_eq!(deserialized.file_name_length, file_name.len() as u8);
        assert_eq!(deserialized.file_name, file_name.into_boxed_str());
    }
}
