use crate::{
    commands::{
        query_command::QueryCommand,
        register_command::{self, REGISTER_COMMAND_NAME},
        service_command::ServiceCommand,
    },
    error::DgetError,
    traits::CliCommand,
};

mod commands;
mod core;
mod error;
mod service;
mod traits;

fn main() {
    let cli = commands::root_command();

    let matches = cli.get_matches();
    let result: Result<_, DgetError>;

    match matches.subcommand() {
        Some((REGISTER_COMMAND_NAME, matches)) => {
            result = register_command::parse_register_command(matches);
        }
        Some((ServiceCommand::NAME, matches)) => result = ServiceCommand::parse_command(matches),
        Some((QueryCommand::NAME, matches)) => result = QueryCommand::parse_command(matches),
        _ => todo!(),
    }

    match result {
        Ok(_) => return,
        Err(e) => match e {
            DgetError::IoError(error) => println!("I/O error: {error:?}"),
            DgetError::ClapError(matches_error) => println!("CLI error: {matches_error:?}"),
            DgetError::SerializeError(error) => println!("Serialize error: {error:?}"),
            DgetError::DeserializeError(error) => println!("Deserialize error: {error:?}"),
            DgetError::RegisterError(register_error_kind) => {
                println!("Register error: {register_error_kind:?}")
            }
            DgetError::RegisterCommandError(register_command_error_kind) => {
                println!("Register command error: {register_command_error_kind:?}")
            }
            DgetError::PathError(path_error_kind) => println!("Path error: {path_error_kind:?}"),
            DgetError::ServiceCommandError(service_command_error_kind) => {
                println!("Service command error: {service_command_error_kind:?}")
            }
            DgetError::QueryCommandError(query_command_error_kind) => {
                println!("Query command error: {query_command_error_kind:?}")
            }
            DgetError::SystemTimeError(system_time_error) => {
                println!("system_time error: {system_time_error}")
            }
            DgetError::FileQueryError(file_query_error) => {
                println!("Library error (FileQuery): {file_query_error:?}")
            }
            DgetError::FileSenderError(file_sender_error) => {
                println!("Library error (FileSender): {file_sender_error:?}")
            }
            DgetError::FileReceiverError(file_receiver_error) => {
                println!("Library error (FileReceiver): {file_receiver_error:?}")
            }
            DgetError::ChunkTransferError(chunk_transfer_error) => {
                println!("Library error (ChunkTransfer): {chunk_transfer_error:?}")
            }
            DgetError::HeaderError(header_error) => {
                println!("Library error (Header): {header_error:?}")
            }
            DgetError::PayloadError(payload_error) => {
                println!("Library error (Payload): {payload_error:?}")
            }
            DgetError::PacketError(packet_error) => {
                println!("Library error (Packet): {packet_error:?}")
            }
            DgetError::AddrParseError(addr_parse_error) => {
                println!("IP Address parse error: {addr_parse_error:?}")
            }
        },
    }
}
