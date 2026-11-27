use crate::file::file_type::FileTypeError::UnknownFileType;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd)]
#[repr(u8)]
pub enum FileType {
    Any,
    TextBasic,
    TextMarkdown,
    VideoMp4,
    ImageJpg,
    ImagePng,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd)]
pub enum FileTypeError {
    UnknownFileType,
}

impl FileType {
    pub fn from_file_extension(file_extension: &str) -> Self {
        match file_extension.to_lowercase().as_str() {
            "txt" => Self::TextBasic,
            "md" => Self::TextMarkdown,
            "mp4" => Self::VideoMp4,
            "jpg" => Self::ImageJpg,
            "jpeg" => Self::ImageJpg,
            "png" => Self::ImagePng,
            _ => Self::Any,
        }
    }
}

impl TryFrom<u8> for FileType {
    type Error = FileTypeError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(FileType::Any),
            1 => Ok(Self::TextBasic),
            2 => Ok(Self::TextMarkdown),
            3 => Ok(Self::VideoMp4),
            4 => Ok(Self::ImageJpg),
            5 => Ok(Self::ImagePng),
            _ => Err(UnknownFileType),
        }
    }
}

impl TryFrom<&str> for FileType {
    type Error = FileTypeError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "any" => Ok(FileType::Any),
            "txt" => Ok(Self::TextBasic),
            "md" => Ok(Self::TextMarkdown),
            "mp4" => Ok(Self::VideoMp4),
            "jpg" => Ok(Self::ImageJpg),
            "jpeg" => Ok(Self::ImageJpg),
            "png" => Ok(Self::ImagePng),
            _ => Err(UnknownFileType),
        }
    }
}
