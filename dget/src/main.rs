use std::env;

use crate::{
    commands::{
        query_command::QueryCommand, register_command::RegisterCommand,
        service_command::ServiceCommand, status_command::StatusCommand,
        transfer_command::TransferCommand,
    },
    error::{DgetError, RootCommandErrorKind},
    traits::CliCommand,
};
use log::{LevelFilter, error};
use simplelog::{ColorChoice, Config, TermLogger, TerminalMode};

mod commands;
mod core;
mod error;
mod service;
mod traits;

fn main() {
    let log_level = match env::var("DGET_LOG_LEVEL") {
        Ok(s) => match s.to_lowercase().as_str() {
            "off" => LevelFilter::Off,
            "error" => LevelFilter::Error,
            "warn" => LevelFilter::Warn,
            "info" => LevelFilter::Info,
            "debug" => LevelFilter::Debug,
            "trace" => LevelFilter::Trace,
            _ => LevelFilter::Info,
        },
        Err(_) => LevelFilter::Info,
    };
    // TODO: log to file?
    TermLogger::init(
        log_level,
        Config::default(),
        TerminalMode::Stdout,
        ColorChoice::Auto,
    )
    .expect("should be able to init logger");

    let cli = commands::root_command();

    let matches = cli.get_matches();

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
