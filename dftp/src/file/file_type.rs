use crate::file::file_type::FileTypeError::UnknownFileType;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd)]
#[repr(u8)]
pub enum FileType {
    Any,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd)]
pub enum FileTypeError {
    UnknownFileType,
}

impl TryFrom<&u8> for FileType {
    type Error = FileTypeError;

    fn try_from(value: &u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(FileType::Any),
            _ => Err(UnknownFileType),
        }
    }
}

impl TryFrom<&str> for FileType {
    type Error = FileTypeError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "any" => Ok(FileType::Any),
            _ => Err(UnknownFileType),
        }
    }
}
