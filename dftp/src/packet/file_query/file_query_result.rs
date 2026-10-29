use alloc::{boxed::Box, string::String};

use crate::{
    file::{
        file_id::{FileId, build_file_id},
        file_type::FileType,
    },
    packet::file_query::{FileQueryError, FileQueryErrorKind},
};

#[derive(Debug)]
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
        let Ok(file_name_str_ref) = str::from_utf8(file_name_bytes) else {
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
            file_name: String::from(file_name_str_ref).into_boxed_str(),
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::file::file_type::FileType;

    use super::*;
    use const_hex as hex;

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
    fn test_file_query_result_new_err_file_name_too_long() {
        let file_name = "MyFileNameIsToooooooooooooooo\
        oooooooooooooooooooooooooooooooooooooooooooooooooooo\
        oooooooooooooooooooooooooooooooooooooooooooooooooooo\
        oooooooooooooooooooooooooooooooooooooooooooooooooooo\
        oooooooooooooooooooooooooooooooooooooooooooooooooooo\
        oooooooooooooooooooooooooooooooooooooooooooooooooooo\
        Long.txt";
        assert!(file_name.len() > u8::MAX as usize);

        let file_data = "My file's data is this text.";
        let file_type = FileType::Any;
        let result = FileQueryResult::new(file_name, &file_data.as_bytes(), file_type).unwrap_err();
        assert_eq!(result.kind, FileQueryErrorKind::ResultFileNameTooLong);
    }

    // #[test]
    // fn test_file_query_result_new_err_file_size_too_big() {} // TODO

    #[test]
    fn test_file_query_result_flat_size_ok() {
        let file_name = "MyFileName.txt";
        let file_data = "My file's data is this text.";
        let file_type = FileType::Any;
        let result = FileQueryResult::new(file_name, &file_data.as_bytes(), file_type).unwrap();

        assert_eq!(
            result.flat_size(),
            size_of::<FileId>()
                + size_of::<FileType>()
                + size_of::<u64>()
                + size_of::<u8>()
                + file_name.len()
        )
    }

    #[test]
    fn test_file_query_result_serialize_ok() {
        let file_type = FileType::Any;
        let file_name = "MyFileName.txt";
        let file_data = "My file's data is this text.";
        let result = FileQueryResult::new(file_name, &file_data.as_bytes(), file_type).unwrap();

        let mut buffer = vec![0u8; result.flat_size()];
        assert!(result.serialize(&mut buffer).is_ok());
        let mut idx = 0;

        assert_eq!(
            buffer[idx..size_of::<FileId>()],
            build_file_id(file_name, file_data.as_bytes())
        );
        idx += size_of::<FileId>();

        assert_eq!(buffer[idx], file_type as u8);
        idx += size_of::<FileType>();

        let file_size_u64 = file_data.len() as u64;
        assert_eq!(
            buffer[idx..idx + size_of::<u64>()],
            file_size_u64.to_le_bytes()
        );
        idx += size_of::<u64>();

        assert_eq!(buffer[idx], file_name.len() as u8);
        idx += size_of::<u8>();

        assert_eq!(
            str::from_utf8(&buffer[idx..idx + file_name.len()]).unwrap(),
            file_name
        );
        // idx += file_name.len();
    }

    #[test]
    fn test_file_query_result_deserialize_ok() {
        todo!()
    }
}
