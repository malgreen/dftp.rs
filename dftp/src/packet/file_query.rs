use alloc::{boxed::Box, string::String};
use core::{fmt::Display, mem::size_of, result::Result};

use crate::file::{
    file_id::{FileId, build_file_id},
    file_type::FileType,
};

#[derive(Debug)]
pub struct FileQueryRequest {
    pub file_type: FileType,
    pub file_name_length: u8,
    pub file_name: Box<str>,
}

impl FileQueryRequest {
    pub fn new(
        file_type_param: FileType,
        file_name_param: &str,
    ) -> Result<FileQueryRequest, FileQueryError> {
        if file_name_param.len() > u8::MAX as usize {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::RequestNameParamTooLong,
            });
        }

        Ok(FileQueryRequest {
            file_type: file_type_param,
            file_name_length: file_name_param.len() as u8,
            file_name: file_name_param.into(),
        })
    }

    pub fn flat_size(&self) -> usize {
        size_of::<u8>() + self.file_name.len() + size_of::<FileType>()
    }

    pub fn serialize(&self, output_buffer: &mut [u8]) -> Result<(), FileQueryError> {
        if output_buffer.len() < self.flat_size() {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::SerializationBufferTooSmall,
            });
        };

        output_buffer[0] = self.file_type as u8;
        output_buffer[1] = self.file_name_length;
        for (i, c) in self.file_name.chars().enumerate() {
            output_buffer[2 + i] = c as u8;
        }

        Ok(())
    }

    pub fn deserialize(input_buffer: &[u8]) -> Result<FileQueryRequest, FileQueryError> {
        let mut idx: usize = 0; // index of the byte (or byte range) that is currently being deserialized

        let Some(file_type_param_byte) = input_buffer.get(idx) else {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::RequestDeserializationFileTypeMisformed,
            });
        };
        let Ok(file_type_param) = FileType::try_from(file_type_param_byte) else {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::RequestFileTypeUnknown,
            });
        };
        idx += 1;

        let Some(file_name_length_param_byte) = input_buffer.get(idx) else {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::RequestDeserializationFileNameLengthMisformed,
            });
        };
        let file_name_length_param = *file_name_length_param_byte as u8;
        idx += 1;

        let flat_size = size_of::<u8>() + (file_name_length_param as usize) + size_of::<FileType>();
        if input_buffer.len() != flat_size {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::RequestDeserializationFileNameLengthWrong,
            });
        }

        let mut file_name_param = String::new();
        file_name_param.reserve(file_name_length_param as usize);
        if file_name_length_param > 0 {
            let end = idx + file_name_length_param as usize;
            if input_buffer[idx..end].len() != file_name_length_param as usize {
                // TODO: this is redundant because end is constructed from idx and length param
                return Err(FileQueryError {
                    kind: FileQueryErrorKind::RequestDeserializationFileNameLengthWrong,
                });
            }

            for c in &input_buffer[2..end] {
                file_name_param.push(*c as char);
            }
        }
        // idx += file_name_param.len();

        Ok(FileQueryRequest {
            file_type: file_type_param,
            file_name_length: file_name_length_param,
            file_name: file_name_param.into_boxed_str(),
        })
    }
}

#[derive(Debug)]
#[repr(C)]
pub struct FileQueryResult {
    pub file_id: FileId,
    pub file_type: FileType,
    pub file_size: u64,
    pub file_name_length: u8,
    pub file_name: Box<str>,
}

impl FileQueryResult {
    pub fn new(
        file_name: &str,
        file_data: &[u8],
        file_type: FileType,
    ) -> Result<FileQueryResult, FileQueryError> {
        let file_id = build_file_id(file_name, file_data);

        if file_name.len() > u8::MAX as usize {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::ResultFileNameTooLong,
            });
        }

        if file_data.len() > u64::MAX as usize {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::ResultFileSizeTooBig,
            });
        }

        Ok(FileQueryResult {
            file_id,
            file_type,
            file_size: file_data.len() as u64,
            file_name_length: file_name.len() as u8,
            file_name: String::from(file_name).into_boxed_str(),
        })
    }
    pub fn flat_size(&self) -> usize {
        size_of::<FileId>()
            + size_of::<FileType>()
            + size_of::<u64>()
            + size_of::<u8>()
            + self.file_name.len()
    }

    pub fn serialize(&self, output_buffer: &mut [u8]) -> Result<(), FileQueryError> {
        if output_buffer.len() < self.flat_size() {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::SerializationBufferTooSmall,
            });
        };
        let mut idx: usize = 0;

        for byte in self.file_id {
            output_buffer[idx] = byte;
            idx += 1;
        }

        output_buffer[idx] = self.file_type as u8;
        idx += 1;

        for byte in self.file_size.to_le_bytes() {
            output_buffer[idx] = byte;
            idx += 1;
        }

        output_buffer[idx] = self.file_name_length;
        idx += 1;

        for char in self.file_name.chars() {
            output_buffer[idx] = char as u8;
            idx += 1;
        }
        Ok(())
    }

    pub fn deserialize(input_buffer: &[u8]) -> Result<FileQueryResult, FileQueryError> {
        let mut idx: usize = 0;

        // file id
        let mut file_id: FileId = [0u8; 32];
        for i in 0..size_of::<FileId>() {
            let Some(byte) = input_buffer.get(i) else {
                return Err(FileQueryError {
                    // TODO: replace with better error
                    kind: FileQueryErrorKind::ResultDeserializationBufferMisformed,
                });
            };
            file_id[i] = *byte; // TODO: safe?
        }
        idx += size_of::<FileId>();

        // file type
        let Some(file_type_byte) = input_buffer.get(idx) else {
            return Err(FileQueryError {
                // TODO: replace with better error
                kind: FileQueryErrorKind::ResultDeserializationBufferMisformed,
            });
        };
        let Ok(file_type) = FileType::try_from(file_type_byte) else {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::ResultFileTypeUnknown,
            });
        };

        // file size
        let mut file_size_bytes = [0u8; size_of::<u64>()];
        let Some(file_size_bytes_ref) = input_buffer.get(idx..idx + size_of::<u64>()) else {
            return Err(FileQueryError {
                // TODO: replace with better error
                kind: FileQueryErrorKind::ResultDeserializationBufferMisformed,
            });
        };
        for (i, byte) in file_size_bytes_ref.iter().enumerate() {
            file_size_bytes[i] = *byte;
        }
        let file_size = u64::from_le_bytes(file_size_bytes);
        idx += size_of::<u64>();

        // file name length
        let Some(file_name_length) = input_buffer.get(idx) else {
            return Err(FileQueryError {
                // TODO: replace with better error
                kind: FileQueryErrorKind::ResultDeserializationBufferMisformed,
            });
        };
        if input_buffer.len()
            != size_of::<FileId>()
                + size_of::<FileType>()
                + size_of::<u64>()
                + size_of::<u8>()
                + (*file_name_length as usize)
        {
            return Err(FileQueryError {
                // TODO: replace with better error
                kind: FileQueryErrorKind::ResultDeserializationBufferMisformed,
            });
        }
        idx += 1;

        // file name
        // let mut file_name = Box::new(a);
        let Some(file_name_bytes) = input_buffer.get(idx..(*file_name_length as usize)) else {
            return Err(FileQueryError {
                // TODO: replace with better error
                kind: FileQueryErrorKind::ResultDeserializationBufferMisformed,
            });
        };
        let Ok(file_name) = str::from_utf8(file_name_bytes) else {
            return Err(FileQueryError {
                // TODO: replace with better error
                kind: FileQueryErrorKind::ResultDeserializationBufferMisformed,
            });
        };

        Ok(FileQueryResult {
            file_id: file_id,
            file_type: file_type,
            file_size: file_size,
            file_name_length: *file_name_length,
            file_name: String::from(file_name).into_boxed_str(),
        })
    }
}

pub type QueryId = [u8; 32];

#[repr(C)]
pub struct FileQueryResponse {
    pub query_id: QueryId,
    pub query_results_length: u8,
    pub query_results: Box<[FileQueryResult]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum FileQueryErrorKind {
    RequestConstruction,
    RequestNameParamTooLong,
    RequestFileTypeUnknown,
    SerializationBufferTooSmall,
    RequestDeserializationBufferTooSmall,
    RequestDeserializationBufferMisformed,
    RequestDeserializationFileTypeMisformed,
    RequestDeserializationFileNameLengthMisformed,
    RequestDeserializationFileNameLengthWrong,
    ResultFileNameTooLong,
    ResultFileSizeTooBig,
    ResultFileTypeUnknown,
    ResultDeserializationBufferMisformed,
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

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;
    use const_hex as hex;

    #[test]
    fn test_file_query_request_new_ok() {
        let file_type_param = FileType::Any;
        let file_name_param = "*MyFileNameParameter*";

        let request = FileQueryRequest::new(
            file_type_param,
            file_name_param, //
        )
        .unwrap();

        assert_eq!(request.file_type, file_type_param);
        assert_eq!(request.file_name_length, file_name_param.len() as u8);
        assert_eq!(request.file_name, file_name_param.into());
    }

    #[test]
    fn test_file_query_request_new_err_name_too_long() {
        let file_type_param = FileType::Any;
        let file_name_param = "*MyFileNameParameterThatIs\
        WayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWay\
        WayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWay\
        WayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWayWay\
        TooLong*";
        assert!(file_name_param.len() > 255);

        let result = FileQueryRequest::new(file_type_param, file_name_param);
        assert!(result.is_err());
        assert!(result.unwrap_err().kind == FileQueryErrorKind::RequestNameParamTooLong);
    }

    #[test]
    fn test_file_query_request_serialize_ok() {
        let file_type_param = FileType::Any;
        let file_name_param = "*MyFileNameParameter*";

        let request = FileQueryRequest::new(file_type_param, file_name_param).unwrap();

        let mut serialized = vec![0u8; request.flat_size()];

        assert!(request.serialize(&mut serialized).is_ok());
        assert_eq!(serialized[0], 0);
        assert_eq!(serialized[1], 21);

        let file_name_param_bytes = file_name_param.as_bytes();
        assert_eq!(&serialized[2..23], file_name_param_bytes);
    }

    #[test]
    fn test_file_query_request_serialize_err_buffer_too_small() {
        let file_type_param = FileType::Any;
        let file_name_param = "*MyFileNameParameter*";

        let request = FileQueryRequest::new(file_type_param, file_name_param).unwrap();

        let mut serialized = vec![0u8; 1];
        let result = request.serialize(&mut serialized);

        assert_eq!(
            result.unwrap_err().kind,
            FileQueryErrorKind::SerializationBufferTooSmall
        );
    }

    #[test]
    fn test_file_query_request_deserialize_ok() {
        let file_type_param = FileType::Any;
        let file_name_param = "*MyFileNameParameter*";

        let mut serialized_request: Vec<u8> = vec![];
        serialized_request.push(file_type_param as u8);
        serialized_request.push(file_name_param.len() as u8);

        for c in file_name_param.chars() {
            serialized_request.push(c as u8);
        }
        let request = FileQueryRequest::deserialize(&serialized_request).unwrap();

        assert_eq!(request.file_type, file_type_param);
        assert_eq!(request.file_name_length, file_name_param.len() as u8);
        assert_eq!(request.file_name, file_name_param.into());
    }

    #[test]
    fn test_file_query_request_deserialize_err_file_type_misformed() {
        let serialized_request: Vec<u8> = vec![];
        let result = FileQueryRequest::deserialize(&serialized_request);

        assert_eq!(
            result.unwrap_err().kind,
            FileQueryErrorKind::RequestDeserializationFileTypeMisformed
        );
    }

    #[test]
    fn test_file_query_request_deserialize_err_file_type_unknown() {
        let mut serialized_request: Vec<u8> = vec![];
        serialized_request.push(255);

        let result = FileQueryRequest::deserialize(&serialized_request);

        assert_eq!(
            result.unwrap_err().kind,
            FileQueryErrorKind::RequestFileTypeUnknown
        );
    }

    #[test]
    fn test_file_query_request_deserialize_err_file_name_length_misformed() {
        let file_type_param = FileType::Any;

        let mut serialized_request: Vec<u8> = vec![];
        serialized_request.push(file_type_param as u8);

        let result = FileQueryRequest::deserialize(&serialized_request);

        assert_eq!(
            result.unwrap_err().kind,
            FileQueryErrorKind::RequestDeserializationFileNameLengthMisformed
        );
    }

    #[test]
    fn test_file_query_request_deserialize_err_file_name_length_wrong() {
        let file_type_param = FileType::Any;
        let file_name_param = "*MyFileNameParameter*";

        let mut serialized_request: Vec<u8> = vec![];
        serialized_request.push(file_type_param as u8);
        serialized_request.push(1); // length of file name should be here

        for c in file_name_param.chars() {
            serialized_request.push(c as u8);
        }
        let result = FileQueryRequest::deserialize(&serialized_request);

        assert_eq!(
            result.unwrap_err().kind,
            FileQueryErrorKind::RequestDeserializationFileNameLengthWrong
        );
    }

    #[test]
    fn test_file_query_request_serialize_and_deserialize_ok() {
        // i.e. an integration test
        // 1. create a file query request
        let file_type = FileType::Any;
        let file_name = String::from("AnotherFileNameParameter*");
        let request = FileQueryRequest::new(file_type, &file_name).unwrap();

        let mut serialized_request: Vec<u8> = vec![0u8; request.flat_size()];
        request.serialize(&mut serialized_request).unwrap();

        let deserialized_request = FileQueryRequest::deserialize(&serialized_request).unwrap();
        assert_eq!(deserialized_request.file_type, file_type);
        assert_eq!(deserialized_request.file_name_length, file_name.len() as u8);
        assert_eq!(deserialized_request.file_name, file_name.into_boxed_str());
    }

    #[test]
    fn test_file_query_result_new_ok() {
        let file_name = "MyFileName.txt";
        let file_data = "My file's data is this text.";
        let file_type = FileType::Any;
        let result = FileQueryResult::new(file_name, &file_data.as_bytes(), file_type).unwrap();
        assert_eq!(
            hex::encode(result.file_id),
            "adbb59229bbb0c26f9601730ec21c2fdcbc505efda5aab883108143e8e1ec25c"
        );
        assert_eq!(result.file_type, file_type);
        assert_eq!(result.file_size, file_data.len() as u64);
        assert_eq!(result.file_name_length, file_name.len() as u8);
        assert_eq!(result.file_name, file_name.into());
    }

    #[test]
    fn test_file_query_result_new_err_file_name_too_long() { todo!() }

    // #[test]
    // fn test_file_query_result_new_err_file_size_too_big() {} // TODO

    #[test]
    fn test_file_query_result_flat_size_ok() { todo!() }

    #[test]
    fn test_file_query_result_serialize_ok() { todo!() }

    #[test]
    fn test_file_query_result_deserialize_ok() { todo!() }
}
