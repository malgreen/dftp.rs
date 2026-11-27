use std::{
    fmt::Display,
    io,
    net::{AddrParseError, IpAddr},
    num::ParseIntError,
    path::PathBuf,
    time::SystemTimeError,
};

use clap::parser::MatchesError;
use const_hex::FromHexError;
use dftp::{
    file::file_hash_tree::FileHashTreeError,
    header::HeaderError,
    packet::PacketError,
    payload::{
        PayloadError, chunk_transfer::ChunkTransferError, file_query::FileQueryError,
        file_receiver::FileReceiverError, file_sender::FileSenderError,
    },
    traits::ByteSerializableError,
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
    RootCommandError(RootCommandErrorKind),
    RegisterCommandError(RegisterCommandErrorKind),
    ServiceCommandError(ServiceCommandErrorKind),
    QueryCommandError(QueryCommandErrorKind),
    TransferCommandError(TransferCommandErrorKind),
    SystemTimeError(SystemTimeError),
    FileQueryError(FileQueryError),
    FileSenderError(FileSenderError),
    FileReceiverError(FileReceiverError),
    ChunkTransferError(ChunkTransferError),
    HeaderError(HeaderError),
    PayloadError(PayloadError),
    PacketError(PacketError),
    AddrParseError(AddrParseError),
    ParseIntError(ParseIntError),
    WrongPeerAddr((IpAddr, IpAddr)),
    FromHexError(FromHexError),
    TransferError(TransferErrorKind),
    ByteSerializableError(ByteSerializableError),
    FileHashTreeError(FileHashTreeError),
}

impl Display for DgetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DgetError::IoError(error) => write!(f, "I/O Error: {error}"),
            DgetError::ClapError(matches_error) => write!(f, "CLI Error: {matches_error}"),
            SerializeError(error) => write!(f, "Serialization Error: {error}"),
            DeserializeError(error) => write!(f, "De-serialization Error: {error}"),
            DgetError::PathError(path_error_kind) => write!(f, "Path Error: {path_error_kind}"),
            DgetError::RegisterError(register_error_kind) => {
                write!(f, "Register Error: {register_error_kind}")
            }
            DgetError::RegisterCommandError(register_command_error_kind) => {
                write!(f, "Register Command Error: {register_command_error_kind}")
            }
            DgetError::ServiceCommandError(service_command_error_kind) => {
                write!(f, "Service Command Error: {service_command_error_kind}")
            }
            DgetError::QueryCommandError(query_command_error_kind) => {
                write!(f, "Query Command Error: {query_command_error_kind}")
            }
            DgetError::TransferCommandError(transfer_command_error_kind) => {
                write!(f, "Transfer Command Error: {transfer_command_error_kind}")
            }
            DgetError::SystemTimeError(system_time_error) => {
                write!(f, "System Time Error: {system_time_error}")
            }
            DgetError::FileQueryError(file_query_error) => {
                write!(f, "File Query Error: {file_query_error:?}")
            }
            DgetError::FileSenderError(file_sender_error) => {
                write!(f, "File Sender Error: {file_sender_error:?}")
            }
            DgetError::FileReceiverError(file_receiver_error) => {
                write!(f, "File Receiver Error: {file_receiver_error:?}")
            }
            DgetError::ChunkTransferError(chunk_transfer_error) => {
                write!(f, "Chunk Transfer Error: {chunk_transfer_error:?}")
            }
            DgetError::HeaderError(header_error) => write!(f, "Header Error: {header_error:?}"),
            DgetError::PayloadError(payload_error) => write!(f, "Payload Error: {payload_error:?}"),
            DgetError::PacketError(packet_error) => write!(f, "Packet Error: {packet_error:?}"),
            DgetError::AddrParseError(addr_parse_error) => {
                write!(f, "Address Parse Error: {addr_parse_error}")
            }
            DgetError::RootCommandError(root_command_error_kind) => {
                write!(f, "Command Error: {root_command_error_kind}")
            }
            DgetError::WrongPeerAddr((expected, actual)) => write!(
                f,
                "Wrong Peer Address - expected '{expected}', actual '{actual}'"
            ),
            DgetError::FromHexError(error) => write!(f, "Hex Decode error: {error}"),
            DgetError::ParseIntError(parse_int_error) => {
                write!(f, "Cannot parse string as integer: {parse_int_error}")
            }
            DgetError::TransferError(transfer_error_kind) => {
                write!(f, "Transfer error: {transfer_error_kind}")
            }
            DgetError::ByteSerializableError(byte_serializable_error) => {
                write!(f, "Byte serialization error: {byte_serializable_error}")
            }
            DgetError::FileHashTreeError(file_hash_tree_error) => {
                write!(f, "File hash tree error: {file_hash_tree_error:?}")
            }
        }
    }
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

impl From<ParseIntError> for DgetError {
    fn from(value: ParseIntError) -> Self {
        DgetError::ParseIntError(value)
    }
}

impl From<FromHexError> for DgetError {
    fn from(value: FromHexError) -> Self {
        DgetError::FromHexError(value)
    }
}

impl From<ByteSerializableError> for DgetError {
    fn from(value: ByteSerializableError) -> Self {
        DgetError::ByteSerializableError(value)
    }
}

impl From<FileHashTreeError> for DgetError {
    fn from(value: FileHashTreeError) -> Self {
        DgetError::FileHashTreeError(value)
    }
}

#[derive(Debug)]
pub enum RootCommandErrorKind {
    UnknownCommand,
}
impl Display for RootCommandErrorKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RootCommandErrorKind::UnknownCommand => write!(f, "Unknown command"),
        }
    }
}

#[derive(Debug)]
pub enum RegisterCommandErrorKind {
    NoPathsGiven,
    UnicodeError,
    UnknownSubCommand,
}
impl Display for RegisterCommandErrorKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RegisterCommandErrorKind::NoPathsGiven => write!(f, "No path arguments given"),
            RegisterCommandErrorKind::UnicodeError => write!(f, "Invalid unicode"),
            RegisterCommandErrorKind::UnknownSubCommand => write!(f, "Unknown sub-command"),
        }
    }
}

#[derive(Debug)]
pub enum RegisterErrorKind {
    AddPathIsNotFileOrDir,
    RemovePathIsNotInRegister,
}

impl Display for RegisterErrorKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RegisterErrorKind::AddPathIsNotFileOrDir => {
                write!(f, "Given path is neither file nor directory")
            }
            RegisterErrorKind::RemovePathIsNotInRegister => {
                write!(f, "Given path is not in register")
            }
        }
    }
}

#[derive(Debug)]
pub enum PathErrorKind {
    CantGetProjectDirs,
}
impl Display for PathErrorKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PathErrorKind::CantGetProjectDirs => write!(f, "Cannot get project directories"),
        }
    }
}

#[derive(Debug)]
pub enum ServiceCommandErrorKind {
    UnknownSubCommand,
}
impl Display for ServiceCommandErrorKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ServiceCommandErrorKind::UnknownSubCommand => write!(f, "Unknown sub-command"),
        }
    }
}

#[derive(Debug)]
pub enum QueryCommandErrorKind {
    MissingIpArg,
    UnknownFileTypeArg,
    // MissingResponse,
}
impl Display for QueryCommandErrorKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            QueryCommandErrorKind::MissingIpArg => write!(f, "Missing IP Address argument"),
            QueryCommandErrorKind::UnknownFileTypeArg => write!(f, "Unknown file type argument"),
            // QueryCommandErrorKind::MissingResponse => write!(f, "Response is missing from file"),
        }
    }
}

#[derive(Debug)]
pub enum TransferCommandErrorKind {
    MissingFileIdArg,
    InvalidFileIdHex,
    MissingIpAddrArg,
    MissingChunkSizeArg,
}
impl Display for TransferCommandErrorKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TransferCommandErrorKind::MissingFileIdArg => write!(f, "Missing File ID argument"),
            TransferCommandErrorKind::InvalidFileIdHex => write!(f, "Invalid File ID hexadecimal"),
            TransferCommandErrorKind::MissingIpAddrArg => write!(f, "Missing IP Address argument"),
            TransferCommandErrorKind::MissingChunkSizeArg => {
                write!(f, "Missing Chunk Size argument")
            }
        }
    }
}

#[derive(Debug)]
pub enum TransferErrorKind {
    MissingInitiatorAddress,
    MissingFilePath,
    FileSizeTooBigForU64(usize),
    FileNameEmpty,
    FileNameInvalidUnicode,
    AddrIsNotASender(IpAddr),
    AddrIsNotAReceiver(IpAddr),
    // TransferMissingSenderId,
    TransferMissingReceiverId,
    ChunkDirectoryPathDoesNotContainName,
    ChunkDirectoryPathDoesContainsInvalidUnicode,
    ChunkDirectoryPathIsInvalidSessionId(PathBuf),
    ChunkIndexInvalid(u64),
    // FileHashTreeTooLarge(usize),
}

impl Display for TransferErrorKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TransferErrorKind::MissingInitiatorAddress => write!(f, "Missing initiator_addr"),
            TransferErrorKind::MissingFilePath => write!(f, "Missing file path"),
            TransferErrorKind::FileSizeTooBigForU64(file_size) => {
                write!(f, "File size too big for u64: {file_size}")
            }
            TransferErrorKind::FileNameEmpty => write!(f, "No file name"),
            TransferErrorKind::FileNameInvalidUnicode => {
                write!(f, "File name contains invalid unicode")
            }
            TransferErrorKind::AddrIsNotASender(ip_addr) => write!(f, "{ip_addr} is not a sender"),
            TransferErrorKind::AddrIsNotAReceiver(ip_addr) => {
                write!(f, "{ip_addr} is not a receiver")
            }
            // TransferErrorKind::TransferMissingSenderId => {
            //     write!(f, "Transfer is missing sender_id")
            // }
            TransferErrorKind::TransferMissingReceiverId => {
                write!(f, "Transfer is missing receiver_id")
            }
            TransferErrorKind::ChunkDirectoryPathDoesNotContainName => {
                write!(f, "chunk directory path name is empty")
            }
            TransferErrorKind::ChunkDirectoryPathDoesContainsInvalidUnicode => {
                write!(f, "chunk directory path name contains invalid unicode")
            }
            TransferErrorKind::ChunkDirectoryPathIsInvalidSessionId(path_buf) => {
                write!(f, "decoded session ID for '{path_buf:?}' is invalid")
            } // TransferErrorKind::FileHashTreeTooLarge(len) => {
            //     write!(
            //         f,
            //         "file hash tree too large: {len} > {MAX_FILE_HASH_TREE_NODE_COUNT}"
            //     )
            // }
            TransferErrorKind::ChunkIndexInvalid(index) => {
                write!(f, "chunk index '{index}' invalid")
            }
        }
    }
}
