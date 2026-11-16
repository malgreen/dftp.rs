use std::path::{self};

use clap::{Arg, ArgAction, ArgMatches, Command};

use crate::{
    core::register::Register,
    error::{
        DgetError::{self, RegisterCommandError},
        RegisterCommandErrorKind::{self, UnicodeError, UnknownSubCommand},
    },
    traits::CliCommand,
};

pub struct RegisterCommand;
impl RegisterCommand {
    const PATH_ARG_ID: &str = "path(s)";
    fn build_path_arg() -> Arg {
        Arg::new(Self::PATH_ARG_ID)
            .help("one or more file or directory path(s)")
            .action(ArgAction::Append)
            .required(true)
    }

    fn parse_path_arg(matches: &ArgMatches) -> Result<Vec<&str>, DgetError> {
        let paths = matches.try_get_many::<String>(Self::PATH_ARG_ID)?;

        let Some(paths) = paths else {
            return Err(RegisterCommandError(RegisterCommandErrorKind::NoPathsGiven));
        };

        Ok(paths.map(|s| s.as_str()).collect())
    }
}
impl CliCommand for RegisterCommand {
    const NAME: &str = "register";

    const ALIAS: &str = "r";

    fn build_command() -> clap::Command {
        Command::new(Self::NAME)
            .alias(Self::ALIAS)
            // .about("Register files for downloading or uploading")
            .subcommand_required(true)
            .arg_required_else_help(true)
            .subcommand(RegisterAddSubCommand::build_command())
            .subcommand(RegisterRemoveSubCommand::build_command())
            .subcommand(RegisterListSubCommand::build_command())
    }

    fn parse_command(matches: &clap::ArgMatches) -> Result<(), DgetError> {
        match matches.subcommand() {
            Some((RegisterAddSubCommand::NAME, matches)) => {
                RegisterAddSubCommand::parse_command(matches)?
            }
            Some((RegisterRemoveSubCommand::NAME, matches)) => {
                RegisterRemoveSubCommand::parse_command(matches)?
            }
            Some((RegisterListSubCommand::NAME, matches)) => {
                RegisterListSubCommand::parse_command(matches)?
            }
            _ => return Err(RegisterCommandError(UnknownSubCommand)),
            // _ => clap::Command::error(&mut self, kind, message)
        }

        Ok(())
    }
}

struct RegisterAddSubCommand;
impl CliCommand for RegisterAddSubCommand {
    const NAME: &str = "add";

    const ALIAS: &str = "a";

    fn build_command() -> clap::Command {
        Command::new(Self::NAME)
            .alias(Self::ALIAS)
            .arg(RegisterCommand::build_path_arg())
            .arg_required_else_help(true)
    }

    fn parse_command(matches: &clap::ArgMatches) -> Result<(), DgetError> {
        let path_strs = RegisterCommand::parse_path_arg(matches)?;

        for path_str in path_strs {
            Register::add_path_to_register(&path::absolute(path_str)?.to_path_buf())?;
        }
        Ok(())
    }
}

struct RegisterRemoveSubCommand;
impl CliCommand for RegisterRemoveSubCommand {
    const NAME: &str = "remove";

    const ALIAS: &str = "r";

    fn build_command() -> clap::Command {
        Command::new(Self::NAME)
            .alias(Self::ALIAS)
            .arg(RegisterCommand::build_path_arg())
            .arg_required_else_help(true)
    }

    fn parse_command(matches: &clap::ArgMatches) -> Result<(), DgetError> {
        let path_strs = RegisterCommand::parse_path_arg(matches)?;

        for path_str in path_strs {
            Register::remove_path_from_register(&path::absolute(path_str)?.to_path_buf())?;
        }

        Ok(())
    }
}

struct RegisterListSubCommand;
impl CliCommand for RegisterListSubCommand {
    const NAME: &str = "list";

    const ALIAS: &str = "ls";

    fn build_command() -> clap::Command {
        Command::new(Self::NAME).alias(Self::ALIAS)
    }

    fn parse_command(_: &clap::ArgMatches) -> Result<(), DgetError> {
        let register = Register::from_register_file_path()?;

        // TODO: pretty print
        for file in register.files.into_iter() {
            let Ok(file_string) = file.into_string() else {
                return Err(RegisterCommandError(UnicodeError));
            };
            println!("(TEMP) {file_string}")
        }

        Ok(())
    }
}
