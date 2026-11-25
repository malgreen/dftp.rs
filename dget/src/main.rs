use crate::{
    commands::{
        query_command::QueryCommand, register_command::RegisterCommand,
        service_command::ServiceCommand, status_command::StatusCommand,
        transfer_command::TransferCommand,
    },
    error::{DgetError, RootCommandErrorKind},
    traits::CliCommand,
};
use log::error;
use simplelog::SimpleLogger;

mod commands;
mod core;
mod error;
mod service;
mod traits;

fn main() {
    SimpleLogger::init(simplelog::LevelFilter::Info, simplelog::Config::default()).unwrap();

    let cli = commands::root_command();

    let matches = cli.get_matches();
    // let result: Result<_, DgetError>;

    let result = match matches.subcommand() {
        Some((RegisterCommand::NAME, matches)) => RegisterCommand::parse(matches),
        Some((ServiceCommand::NAME, matches)) => ServiceCommand::parse(matches),
        Some((QueryCommand::NAME, matches)) => QueryCommand::parse(matches),
        Some((TransferCommand::NAME, matches)) => TransferCommand::parse(matches),
        Some((StatusCommand::NAME, matches)) => StatusCommand::parse(matches),
        _ => Err(DgetError::RootCommandError(
            RootCommandErrorKind::UnknownCommand,
        )),
    };

    if let Err(e) = result {
        error!("{e}");
    }
}
