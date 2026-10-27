use crate::file::file_type::FileTypeError::UnknownFileType;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd)]
#[repr(u8)]
pub enum FileType {
    Any,
}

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
