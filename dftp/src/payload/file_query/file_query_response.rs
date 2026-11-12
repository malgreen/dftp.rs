use alloc::{boxed::Box, vec::Vec};

use crate::{
    constants::MAX_RESULTS,
    file::{file_id::FileId, file_type::FileType},
    payload::file_query::{
        FileQueryError, FileQueryErrorKind, QueryId, file_query_result::FileQueryResult,
    },
    traits::ByteSerializable,
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone)]
pub struct FileQueryResponse {
    pub query_id: QueryId,
    pub query_results_length: u8,
    pub query_results: Box<[FileQueryResult]>,
}

impl FileQueryResponse {
    pub fn new(
        query_id: QueryId,
        query_results: &[FileQueryResult],
    ) -> Result<FileQueryResponse, FileQueryError> {
        if query_results.len() > MAX_RESULTS {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::ResponseTooManyResults,
            });
        }

        Ok(FileQueryResponse {
            query_id: query_id,
            query_results_length: query_results.len() as u8,
            query_results: query_results.into(),
        })
    }
}

impl ByteSerializable<FileQueryResponse, FileQueryError> for FileQueryResponse {
    fn size_in_bytes(&self) -> usize {
        size_of::<QueryId>()
            + size_of::<u8>()
            + self
                .query_results
                .iter()
                .fold(0, |acc, result| acc + result.size_in_bytes())
    }

    fn to_bytes_buffer(&self, buffer: &mut [u8]) -> Result<(), FileQueryError> {
        if buffer.len() != self.size_in_bytes() {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::SerializationBufferWrongLength,
            });
        }

        let mut idx: usize = 0;

        for byte in self.query_id {
            buffer[idx] = byte;
            idx += 1;
        }

        buffer[idx] = self.query_results_length;
        idx += 1;

        for result in &self.query_results {
            let mut result_buffer = vec![0u8; result.size_in_bytes()].into_boxed_slice();
            result.to_bytes_buffer(result_buffer.as_mut())?;
            for byte in result_buffer {
                buffer[idx] = byte;
                idx += 1;
            }
        }

        Ok(())
    }

    fn from_bytes(buffer: &[u8]) -> Result<FileQueryResponse, FileQueryError> {
        let mut idx: usize = 0;

        let mut query_id: QueryId = [0u8; size_of::<QueryId>()];
        let Some(query_id_bytes) = buffer.get(idx..idx + size_of::<QueryId>()) else {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::ResponseDeserializationQueryIdMisformed,
            });
        };
        for byte in query_id_bytes {
            query_id[idx] = *byte;
            idx += size_of::<u8>();
        }

        let Some(&query_results_length) = buffer.get(idx) else {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::ResponseDeserializationQueryResultsLengthMisformed,
            });
        };
        idx += size_of::<u8>();

        let mut query_results: Vec<FileQueryResult> = vec![];
        for _ in 0..query_results_length {
            let Some(result_file_name_length) =
                buffer.get(idx + size_of::<FileId>() + size_of::<FileType>() + size_of::<u64>())
            else {
                return Err(FileQueryError {
                    kind: FileQueryErrorKind::ResponseDeserializationQueryResultsMisformed,
                });
            };
            let result_size = size_of::<FileId>()
                + size_of::<FileType>()
                + size_of::<u64>()
                + size_of::<u8>()
                + *result_file_name_length as usize;
            let result = FileQueryResult::from_bytes(&buffer[idx..idx + result_size])?;
            idx += result.size_in_bytes();
            query_results.push(result);
        }

        Ok(FileQueryResponse {
            query_id: query_id,
            query_results_length: query_results_length,
            query_results: query_results.into_boxed_slice(),
        })
    }
}

#[cfg(test)]
mod tests {

    use crate::{
        file::{
            file_id::{FileId, build_file_id},
            file_type::FileType,
        },
        payload::file_query::{
            FileQueryErrorKind, FileQueryResponse, FileQueryResult, QueryId, build_query_id,
        },
        traits::ByteSerializable,
    };

    #[test]
    fn test_file_query_response_new_ok() {
        let query_id = build_query_id(123456789u64, "*", FileType::Any);
        let query_results =
            vec![FileQueryResult::new("file_name", "file_data".as_bytes(), FileType::Any).unwrap()];

        let response = FileQueryResponse::new(query_id, &query_results).unwrap();

        assert_eq!(response.query_id, query_id);
        assert_eq!(response.query_results_length, query_results.len() as u8);
        assert_eq!(response.query_results[0].file_id, query_results[0].file_id);
        assert_eq!(
            response.query_results[0].file_type,
            query_results[0].file_type
        );
        assert_eq!(
            response.query_results[0].file_size,
            query_results[0].file_size
        );
        assert_eq!(
            response.query_results[0].file_name_length,
            query_results[0].file_name_length
        );
        assert_eq!(
            response.query_results[0].file_name,
            query_results[0].file_name
        );
    }

    #[test]
    fn test_file_query_response_new_err_too_many_results() {
        let query_id = build_query_id(123456789u64, "*", FileType::Any);
        let mut query_results =
            vec![FileQueryResult::new("file_name", "file_data".as_bytes(), FileType::Any).unwrap()];
        for _ in 0..300 {
            query_results.push(query_results[0].clone());
        }

        let response = FileQueryResponse::new(query_id, &query_results);
        assert_eq!(
            response.unwrap_err().kind,
            FileQueryErrorKind::ResponseTooManyResults
        );
    }

    #[test]
    fn test_file_query_response_serialized_size_ok() {
        let result_1_type = FileType::Any;
        let result_1_name = "MyFileName.txt";
        let result_1_data = "My file's data is this text.";
        let result_1 =
            FileQueryResult::new(result_1_name, &result_1_data.as_bytes(), result_1_type).unwrap();

        let result_2_type = FileType::Any;
        let result_2_name = "MyOtherFileName.txt";
        let result_2_data = "My other file's data is this text.";
        let result_2 =
            FileQueryResult::new(result_2_name, &result_2_data.as_bytes(), result_2_type).unwrap();

        let query_id = build_query_id(123456789u64, "*", FileType::Any);
        let query_results = vec![result_1, result_2];

        let response = FileQueryResponse::new(query_id, &query_results).unwrap();
        assert_eq!(
            response.size_in_bytes(),
            size_of::<QueryId>()
                + size_of::<u8>()
                + query_results[1].size_in_bytes()
                + query_results[0].size_in_bytes()
        )
    }

    #[test]
    fn test_file_query_response_serialize_ok() {
        let result_1_type = FileType::Any;
        let result_1_name = "MyFileName.txt";
        let result_1_data = "My file's data is this text.";
        let result_1 =
            FileQueryResult::new(result_1_name, &result_1_data.as_bytes(), result_1_type).unwrap();

        let result_2_type = FileType::Any;
        let result_2_name = "MyOtherFileName.txt";
        let result_2_data = "My other file's data is this text.";
        let result_2 =
            FileQueryResult::new(result_2_name, &result_2_data.as_bytes(), result_2_type).unwrap();

        let query_id = build_query_id(123456789u64, "*", FileType::Any);
        let query_results = vec![result_1, result_2];

        let response = FileQueryResponse::new(query_id, &query_results).unwrap();

        let mut buffer = vec![0u8; response.size_in_bytes()];
        let mut idx = 0;

        assert!(response.to_bytes_buffer(&mut buffer).is_ok());

        assert_eq!(buffer[idx..idx + size_of::<QueryId>()], query_id);
        idx += size_of::<QueryId>();

        assert_eq!(buffer[idx], query_results.len() as u8);
        idx += 1;

        // check result 1
        assert_eq!(
            buffer[idx..idx + size_of::<FileId>()],
            build_file_id(result_1_name, result_1_data.as_bytes())
        );
        idx += size_of::<FileId>();

        assert_eq!(buffer[idx], result_1_type as u8);
        idx += size_of::<FileType>();

        let file_size_u64 = result_1_data.len() as u64;
        assert_eq!(
            buffer[idx..idx + size_of::<u64>()],
            file_size_u64.to_le_bytes()
        );
        idx += size_of::<u64>();

        assert_eq!(buffer[idx], result_1_name.len() as u8);
        idx += size_of::<u8>();

        assert_eq!(
            str::from_utf8(&buffer[idx..idx + result_1_name.len()]).unwrap(),
            result_1_name
        );
        idx += result_1_name.len();

        // check result 2
        assert_eq!(
            buffer[idx..idx + size_of::<FileId>()],
            build_file_id(result_2_name, result_2_data.as_bytes())
        );
        idx += size_of::<FileId>();

        assert_eq!(buffer[idx], result_2_type as u8);
        idx += size_of::<FileType>();

        let file_size_u64 = result_2_data.len() as u64;
        assert_eq!(
            buffer[idx..idx + size_of::<u64>()],
            file_size_u64.to_le_bytes()
        );
        idx += size_of::<u64>();

        assert_eq!(buffer[idx], result_2_name.len() as u8);
        idx += size_of::<u8>();

        assert_eq!(
            str::from_utf8(&buffer[idx..idx + result_2_name.len()]).unwrap(),
            result_2_name
        );
        // idx += result_2_name.len();
    }

    #[test]
    fn test_file_query_response_deserialize_ok() {
        let result_1_type = FileType::Any;
        let result_1_name = "MyFileName.txt";
        let result_1_data = "My file's data is this text.";
        let result_1 =
            FileQueryResult::new(result_1_name, &result_1_data.as_bytes(), result_1_type).unwrap();
        let result_1_id = result_1.file_id;

        let result_2_type = FileType::Any;
        let result_2_name = "MyOtherFileName.txt";
        let result_2_data = "My other file's data is this text.";
        let result_2 =
            FileQueryResult::new(result_2_name, &result_2_data.as_bytes(), result_2_type).unwrap();
        let result_2_id = result_2.file_id;

        let query_id = build_query_id(123456789u64, "*", FileType::Any);
        let query_results = vec![result_1, result_2];

        let mut buffer = vec![];
        // let mut idx = 0;

        for byte in query_id {
            buffer.push(byte);
        }

        buffer.push(query_results.len() as u8);

        let mut result_1_buffer = vec![0u8; query_results[0].size_in_bytes()];
        assert!(
            query_results[0]
                .to_bytes_buffer(&mut result_1_buffer)
                .is_ok()
        );
        buffer.append(&mut result_1_buffer);

        let mut result_2_buffer = vec![0u8; query_results[1].size_in_bytes()];
        assert!(
            query_results[1]
                .to_bytes_buffer(&mut result_2_buffer)
                .is_ok()
        );
        buffer.append(&mut result_2_buffer);

        let response = FileQueryResponse::from_bytes(&buffer).unwrap();

        assert_eq!(response.query_id, query_id);
        assert_eq!(response.query_results_length, query_results.len() as u8);
        // check result 1
        assert_eq!(response.query_results[0].file_id, result_1_id);
        assert_eq!(response.query_results[0].file_type, result_1_type);
        assert_eq!(
            response.query_results[0].file_size,
            result_1_data.len() as u64
        );
        assert_eq!(
            response.query_results[0].file_name_length,
            result_1_name.len() as u8
        );
        assert_eq!(response.query_results[0].file_name, result_1_name.into());

        // check result 2
        assert_eq!(response.query_results[1].file_id, result_2_id);
        assert_eq!(response.query_results[1].file_type, result_2_type);
        assert_eq!(
            response.query_results[1].file_size,
            result_2_data.len() as u64
        );
        assert_eq!(
            response.query_results[1].file_name_length,
            result_2_name.len() as u8
        );
        assert_eq!(response.query_results[1].file_name, result_2_name.into());
    }

    #[test]
    fn test_file_query_response_serialize_and_deserialize_ok() {
        let result_1_type = FileType::Any;
        let result_1_name = "MyFileName.txt";
        let result_1_data = "My file's data is this text.";
        let result_1 =
            FileQueryResult::new(result_1_name, &result_1_data.as_bytes(), result_1_type).unwrap();
        let result_1_id = result_1.file_id;

        let result_2_type = FileType::Any;
        let result_2_name = "MyOtherFileName.txt";
        let result_2_data = "My other file's data is this text.";
        let result_2 =
            FileQueryResult::new(result_2_name, &result_2_data.as_bytes(), result_2_type).unwrap();
        let result_2_id = result_2.file_id;

        let query_id = build_query_id(123456789u64, "*", FileType::Any);
        let query_results = vec![result_1, result_2];

        let response = FileQueryResponse::new(query_id, &query_results).unwrap();

        let mut buffer = vec![0u8; response.size_in_bytes()];
        // let mut idx = 0;

        assert!(response.to_bytes_buffer(&mut buffer).is_ok());

        let deserialized = FileQueryResponse::from_bytes(&buffer).unwrap();
        assert_eq!(deserialized.query_id, query_id);
        assert_eq!(deserialized.query_results_length, query_results.len() as u8);

        // check result 1
        assert_eq!(deserialized.query_results[0].file_id, result_1_id);
        assert_eq!(deserialized.query_results[0].file_type, result_1_type);
        assert_eq!(
            deserialized.query_results[0].file_size,
            result_1_data.len() as u64
        );
        assert_eq!(
            deserialized.query_results[0].file_name_length,
            result_1_name.len() as u8
        );
        assert_eq!(
            deserialized.query_results[0].file_name,
            result_1_name.into()
        );

        // check result 2
        assert_eq!(deserialized.query_results[1].file_id, result_2_id);
        assert_eq!(deserialized.query_results[1].file_type, result_2_type);
        assert_eq!(
            deserialized.query_results[1].file_size,
            result_2_data.len() as u64
        );
        assert_eq!(
            deserialized.query_results[1].file_name_length,
            result_2_name.len() as u8
        );
        assert_eq!(
            deserialized.query_results[1].file_name,
            result_2_name.into()
        );
    }
}
