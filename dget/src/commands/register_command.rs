use std::path::{self};

use clap::{Arg, ArgAction, ArgMatches, Command};

use crate::{
    core::register::Register,
    error::{
        DgetError::{self, RegisterCommandError},
        RegisterCommandErrorKind::{self, UnicodeError, UnknownSubCommand},
    },
    traits::{CliArg, CliCommand},
};

pub struct RegisterCommand;
impl CliCommand for RegisterCommand {
    const NAME: &str = "register";

    const ALIAS: &str = "r";

    fn build() -> clap::Command {
        Command::new(Self::NAME)
            .alias(Self::ALIAS)
            // .about("Register files for downloading or uploading")
            .subcommand_required(true)
            .arg_required_else_help(true)
            .subcommand(RegisterAddSubCommand::build())
            .subcommand(RegisterRemoveSubCommand::build())
            .subcommand(RegisterListSubCommand::build())
    }

    fn parse(matches: &clap::ArgMatches) -> Result<(), DgetError> {
        match matches.subcommand() {
            Some((RegisterAddSubCommand::NAME, matches)) => RegisterAddSubCommand::parse(matches)?,
            Some((RegisterRemoveSubCommand::NAME, matches)) => {
                RegisterRemoveSubCommand::parse(matches)?
            }
            Some((RegisterListSubCommand::NAME, matches)) => {
                RegisterListSubCommand::parse(matches)?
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

    fn build() -> clap::Command {
        Command::new(Self::NAME)
            .alias(Self::ALIAS)
            .arg(PathsArg::build())
            .arg_required_else_help(true)
    }

    fn parse(matches: &clap::ArgMatches) -> Result<(), DgetError> {
        let path_strs = PathsArg::parse(&matches)?;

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

    fn build() -> clap::Command {
        Command::new(Self::NAME)
            .alias(Self::ALIAS)
            .arg(PathsArg::build())
            .arg_required_else_help(true)
    }

    fn parse(matches: &clap::ArgMatches) -> Result<(), DgetError> {
        let path_strs = PathsArg::parse(&matches)?;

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

    fn build() -> clap::Command {
        Command::new(Self::NAME).alias(Self::ALIAS)
    }

    fn parse(_: &clap::ArgMatches) -> Result<(), DgetError> {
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

struct PathsArg;
impl<'a> CliArg<'a, Vec<&'a str>> for PathsArg {
    const ID: &str = "path(s)";

    const LONG: &str = "path";

    const SHORT: &str = "p";

    fn build() -> clap::Arg {
        Arg::new(Self::ID)
            .help("one or more file or directory path(s)")
            .action(ArgAction::Append)
            .required(true)
    }

    fn parse(matches: &'a clap::ArgMatches) -> Result<Vec<&'a str>, DgetError> {
        let paths = matches.try_get_many::<String>(Self::ID)?;

        let Some(paths) = paths else {
            return Err(RegisterCommandError(RegisterCommandErrorKind::NoPathsGiven));
        };

        Ok(paths.map(|s| s.as_str()).collect())
    }
}
