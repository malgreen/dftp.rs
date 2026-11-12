use std::{io, net::AddrParseError, time::SystemTimeError};

use clap::parser::MatchesError;
use dftp::{
    header::HeaderError,
    packet::PacketError,
    payload::{
        PayloadError, chunk_transfer::ChunkTransferError, file_query::FileQueryError,
        file_receiver::FileReceiverError, file_sender::FileSenderError,
    },
};

use crate::error::DgetError::{DeserializeError, SerializeError};

#[derive(Debug)]
pub enum DgetError {
    IoError(io::Error),
    ClapError(MatchesError),
    SerializeError(toml::ser::Error),
    DeserializeError(toml::de::Error),
    PathError(PathErrorKind),
    RegisterError(RegisterErrorKind),
    RegisterCommandError(RegisterCommandErrorKind),
    ServiceCommandError(ServiceCommandErrorKind),
    QueryCommandError(QueryCommandErrorKind),
    SystemTimeError(SystemTimeError),
    FileQueryError(FileQueryError),
    FileSenderError(FileSenderError),
    FileReceiverError(FileReceiverError),
    ChunkTransferError(ChunkTransferError),
    HeaderError(HeaderError),
    PayloadError(PayloadError),
    PacketError(PacketError),
    AddrParseError(AddrParseError),
}

// TODO: is there an easier/cleaner way to do this?
impl From<io::Error> for DgetError {
    fn from(value: io::Error) -> Self {
        DgetError::IoError(value)
    }
}

impl From<MatchesError> for DgetError {
    fn from(value: MatchesError) -> Self {
        DgetError::ClapError(value)
    }
}

impl From<toml::ser::Error> for DgetError {
    fn from(value: toml::ser::Error) -> Self {
        SerializeError(value)
    }
}

impl From<toml::de::Error> for DgetError {
    fn from(value: toml::de::Error) -> Self {
        DeserializeError(value)
    }
}

impl From<SystemTimeError> for DgetError {
    fn from(value: SystemTimeError) -> Self {
        DgetError::SystemTimeError(value)
    }
}

impl From<FileQueryError> for DgetError {
    fn from(value: FileQueryError) -> Self {
        DgetError::FileQueryError(value)
    }
}

impl From<FileSenderError> for DgetError {
    fn from(value: FileSenderError) -> Self {
        DgetError::FileSenderError(value)
    }
}

impl From<FileReceiverError> for DgetError {
    fn from(value: FileReceiverError) -> Self {
        DgetError::FileReceiverError(value)
    }
}

impl From<ChunkTransferError> for DgetError {
    fn from(value: ChunkTransferError) -> Self {
        DgetError::ChunkTransferError(value)
    }
}

impl From<HeaderError> for DgetError {
    fn from(value: HeaderError) -> Self {
        DgetError::HeaderError(value)
    }
}

impl From<PayloadError> for DgetError {
    fn from(value: PayloadError) -> Self {
        DgetError::PayloadError(value)
    }
}

impl From<PacketError> for DgetError {
    fn from(value: PacketError) -> Self {
        DgetError::PacketError(value)
    }
}

impl From<AddrParseError> for DgetError {
    fn from(value: AddrParseError) -> Self {
        DgetError::AddrParseError(value)
    }
}

#[derive(Debug)]
pub enum RegisterCommandErrorKind {
    NoPathsGiven,
    UnicodeError,
    UnknownSubCommand,
}

#[derive(Debug)]
pub enum RegisterErrorKind {
    AddPathIsNotFileOrDir,
    RemovePathIsNotInRegister,
}

#[derive(Debug)]
pub enum PathErrorKind {
    CantGetProjectDirs,
}

#[derive(Debug)]
pub enum ServiceCommandErrorKind {
    UnknownSubCommand,
}

#[derive(Debug)]
pub enum QueryCommandErrorKind {
    MissingIpArg,
    UnknownFileTypeArg,
}
