use alloc::{boxed::Box, string::String};

use crate::{
    file::{
        file_id::{FileId, build_file_id},
        file_type::FileType,
    },
    payload::file_query::{FileQueryError, FileQueryErrorKind},
    traits::ByteSerializable,
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone)]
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
}

impl ByteSerializable<FileQueryResult, FileQueryError> for FileQueryResult {
    fn size_in_bytes(&self) -> usize {
        size_of::<FileId>()
            + size_of::<FileType>()
            + size_of::<u64>()
            + size_of::<u8>()
            + self.file_name.len()
    }

    fn to_bytes_buffer(&self, buffer: &mut [u8]) -> Result<(), FileQueryError> {
        if buffer.len() < self.size_in_bytes() {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::SerializationBufferTooSmall,
            });
        };
        let mut idx: usize = 0;

        for byte in self.file_id {
            buffer[idx] = byte;
            idx += 1;
        }

        buffer[idx] = self.file_type as u8;
        idx += 1;

        for byte in self.file_size.to_le_bytes() {
            buffer[idx] = byte;
            idx += 1;
        }

        buffer[idx] = self.file_name_length;
        idx += 1;

        for char in self.file_name.chars() {
            buffer[idx] = char as u8;
            idx += 1;
        }
        Ok(())
    }

    fn from_bytes(buffer: &[u8]) -> Result<FileQueryResult, FileQueryError> {
        let mut idx: usize = 0;

        // file id
        let mut file_id: FileId = [0u8; 32];
        for i in 0..size_of::<FileId>() {
            let Some(byte) = buffer.get(i) else {
                return Err(FileQueryError {
                    kind: FileQueryErrorKind::ResultDeserializationFileIdMisformed,
                });
            };
            file_id[i] = *byte;
        }
        idx += size_of::<FileId>();

        // file type
        let Some(file_type_byte) = buffer.get(idx) else {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::ResultDeserializationFileTypeMisformed,
            });
        };
        let Ok(file_type) = FileType::try_from(*file_type_byte) else {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::ResultFileTypeUnknown,
            });
        };
        idx += size_of::<FileType>();

        // file size
        let mut file_size_bytes = [0u8; size_of::<u64>()];
        let Some(file_size_bytes_ref) = buffer.get(idx..idx + size_of::<u64>()) else {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::ResultDeserializationFileSizeMisformed,
            });
        };
        for (i, byte) in file_size_bytes_ref.iter().enumerate() {
            file_size_bytes[i] = *byte;
        }
        let file_size = u64::from_le_bytes(file_size_bytes);
        idx += size_of::<u64>();

        // file name length
        let Some(file_name_length) = buffer.get(idx) else {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::ResultDeserializationFileNameLengthMisformed,
            });
        };
        if buffer.len()
            != size_of::<FileId>()
                + size_of::<FileType>()
                + size_of::<u64>()
                + size_of::<u8>()
                + (*file_name_length as usize)
        {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::ResultDeserializationBufferWrongLength,
            });
        }
        idx += 1;

        // file name
        let Some(file_name_bytes) = buffer.get(idx..idx + (*file_name_length as usize)) else {
            return Err(FileQueryError {
                // TODO: I believe this is unreachable because of the length check
                kind: FileQueryErrorKind::ResultDeserializationFileNameMisformed,
            });
        };
        let Ok(file_name_str_ref) = str::from_utf8(file_name_bytes) else {
            return Err(FileQueryError {
                kind: FileQueryErrorKind::ResultDeserializationFileNameInvalidUtf8,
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
    use alloc::vec::Vec;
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
            result.size_in_bytes(),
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

        let mut buffer = vec![0u8; result.size_in_bytes()];
        assert!(result.to_bytes_buffer(&mut buffer).is_ok());
        let mut idx = 0;

        assert_eq!(
            buffer[idx..idx + size_of::<FileId>()],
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
    fn test_file_query_result_serialize_err_buffer_too_small() {
        let file_type = FileType::Any;
        let file_name = "MyFileName.txt";
        let file_data = "My file's data is this text.";
        let result = FileQueryResult::new(file_name, &file_data.as_bytes(), file_type).unwrap();

        let mut buffer = vec![0u8; 1];
        assert_eq!(
            result.to_bytes_buffer(&mut buffer).unwrap_err().kind,
            FileQueryErrorKind::SerializationBufferTooSmall
        );
    }

    #[test]
    fn test_file_query_result_deserialize_ok() {
        let file_type = FileType::Any;
        let file_name = "MyFileName.txt";
        let file_data = "My file's data is this text.";

        let file_id = build_file_id(file_name, file_data.as_bytes());
        let file_size = file_data.len() as u64;

        let mut buffer: Vec<u8> = vec![];

        for byte in file_id {
            buffer.push(byte);
        }
        buffer.push(file_type as u8);
        for byte in file_size.to_le_bytes() {
            buffer.push(byte);
        }
        buffer.push(file_name.len() as u8);
        for char in file_name.chars() {
            buffer.push(char as u8);
        }

        let result = FileQueryResult::from_bytes(&buffer).unwrap();
        assert_eq!(result.file_id, file_id);
        assert_eq!(result.file_type, file_type);
        assert_eq!(result.file_size, file_size);
        assert_eq!(result.file_name_length, file_name.len() as u8);
        assert_eq!(result.file_name, file_name.into());
    }

    #[test]
    fn test_file_query_result_deserialize_err_file_id_misformed() {
        let buffer: Vec<u8> = vec![0u8, 1u8, 2u8, 3u8];

        assert_eq!(
            FileQueryResult::from_bytes(&buffer).unwrap_err().kind,
            FileQueryErrorKind::ResultDeserializationFileIdMisformed
        );
    }

    #[test]
    fn test_file_query_result_deserialize_err_file_type_misformed() {
        let file_name = "MyFileName.txt";
        let file_data = "My file's data is this text.";

        let file_id = build_file_id(file_name, file_data.as_bytes());

        let mut buffer: Vec<u8> = vec![];

        for byte in file_id {
            buffer.push(byte);
        }

        assert_eq!(
            FileQueryResult::from_bytes(&buffer).unwrap_err().kind,
            FileQueryErrorKind::ResultDeserializationFileTypeMisformed
        );
    }

    #[test]
    fn test_file_query_result_deserialize_err_file_type_unknown() {
        let file_name = "MyFileName.txt";
        let file_data = "My file's data is this text.";
        let file_type = u8::MAX;

        let file_id = build_file_id(file_name, file_data.as_bytes());

        let mut buffer: Vec<u8> = vec![];

        for byte in file_id {
            buffer.push(byte);
        }

        buffer.push(file_type);

        assert_eq!(
            FileQueryResult::from_bytes(&buffer).unwrap_err().kind,
            FileQueryErrorKind::ResultFileTypeUnknown
        );
    }

    #[test]
    fn test_file_query_result_deserialize_err_file_size_misformed() {
        let file_name = "MyFileName.txt";
        let file_data = "My file's data is this text.";
        let file_type = FileType::Any;

        let file_id = build_file_id(file_name, file_data.as_bytes());

        let mut buffer: Vec<u8> = vec![];

        for byte in file_id {
            buffer.push(byte);
        }

        buffer.push(file_type as u8);

        assert_eq!(
            FileQueryResult::from_bytes(&buffer).unwrap_err().kind,
            FileQueryErrorKind::ResultDeserializationFileSizeMisformed
        );
    }

    #[test]
    fn test_file_query_result_deserialize_err_file_name_length_misformed() {
        let file_name = "MyFileName.txt";
        let file_data = "My file's data is this text.";
        let file_type = FileType::Any;

        let file_id = build_file_id(file_name, file_data.as_bytes());
        let file_size = file_data.len();

        let mut buffer: Vec<u8> = vec![];

        for byte in file_id {
            buffer.push(byte);
        }

        buffer.push(file_type as u8);

        for byte in file_size.to_le_bytes() {
            buffer.push(byte);
        }

        assert_eq!(
            FileQueryResult::from_bytes(&buffer).unwrap_err().kind,
            FileQueryErrorKind::ResultDeserializationFileNameLengthMisformed
        );
    }

    #[test]
    fn test_file_query_result_deserialize_err_buffer_wrong_length() {
        let file_name = "MyFileName.txt";
        let file_data = "My file's data is this text.";
        let file_type = FileType::Any;

        let file_id = build_file_id(file_name, file_data.as_bytes());
        let file_size = file_data.len();

        let mut buffer: Vec<u8> = vec![];

        for byte in file_id {
            buffer.push(byte);
        }

        buffer.push(file_type as u8);

        for byte in file_size.to_le_bytes() {
            buffer.push(byte);
        }

        buffer.push(200);

        assert_eq!(
            FileQueryResult::from_bytes(&buffer).unwrap_err().kind,
            FileQueryErrorKind::ResultDeserializationBufferWrongLength
        );
    }

    // #[test]
    // fn test_file_query_result_deserialize_err_file_name_misformed() {}

    #[test]
    fn test_file_query_result_deserialize_err_file_name_invalid_utf8() {
        let file_name = "MyFileName.txt";
        let file_data = "My file's data is this text.";
        let file_type = FileType::Any;

        let file_id = build_file_id(file_name, file_data.as_bytes());
        let file_size = file_data.len();

        let mut buffer: Vec<u8> = vec![];

        for byte in file_id {
            buffer.push(byte);
        }

        buffer.push(file_type as u8);

        for byte in file_size.to_le_bytes() {
            buffer.push(byte);
        }

        buffer.push(file_name.len() as u8);
        buffer.append(&mut vec![0x80; file_name.len()]); // continuation bytes only

        assert_eq!(
            FileQueryResult::from_bytes(&buffer).unwrap_err().kind,
            FileQueryErrorKind::ResultDeserializationFileNameInvalidUtf8
        );
    }
}
