use crate::{
    commands::{
        query_command::QueryCommand, register_command::RegisterCommand,
        service_command::ServiceCommand, status_command::StatusCommand,
        transfer_command::TransferCommand,
    },
    traits::CliCommand,
};

pub mod query_command;
pub mod register_command;
pub mod service_command;
pub mod status_command;
pub mod transfer_command;

pub fn root_command() -> clap::Command {
    clap::Command::new(env!("CARGO_PKG_NAME"))
        .version(env!("CARGO_PKG_VERSION"))
        .propagate_version(true)
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(RegisterCommand::build())
        .subcommand(ServiceCommand::build())
        .subcommand(QueryCommand::build())
        .subcommand(TransferCommand::build())
        .subcommand(StatusCommand::build())
}
