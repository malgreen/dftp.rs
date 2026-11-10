use crate::{commands::service_command::ServiceCommand, traits::CliCommand};

pub mod register_command;
pub mod service_command;

pub fn root_command() -> clap::Command {
    clap::Command::new(env!("CARGO_PKG_NAME"))
        .version(env!("CARGO_PKG_VERSION"))
        .propagate_version(true)
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(register_command::build_register_command())
        .subcommand(ServiceCommand::build_command())
}
