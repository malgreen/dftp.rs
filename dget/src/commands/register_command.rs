use std::{
    fs::{self, OpenOptions},
    io::Read,
    path::{self},
};

use clap::{ArgAction, Command};
use dftp::file::{file_id::build_file_id, file_type::FileType};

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

        // TODO: improve
        for file in register.files {
            if !fs::exists(&file)? {
                // register.files.remove(file);
                continue;
            }
            let Some(file_name_str) = file.file_name().unwrap_or_default().to_str() else {
                return Err(RegisterCommandError(UnicodeError));
            };

            let mut open_file = OpenOptions::new().read(true).open(&file)?;
            let mut file_content = vec![];
            open_file.lock()?;
            open_file.read_to_end(&mut file_content)?;
            open_file.unlock()?;

            let file_id = build_file_id(file_name_str, &file_content);

            let file_type = FileType::from_file_extension(
                file.extension()
                    .unwrap_or_default()
                    .to_str()
                    .unwrap_or_default(),
            );

            let Ok(file_string) = file.into_string() else {
                return Err(RegisterCommandError(UnicodeError));
            };

            println!(
                "
path: {file_string}
id: {}
type: {file_type:?}
",
                const_hex::encode(file_id),
            )
        }

        Ok(())
    }
}

struct PathsArg;
impl CliArg<Vec<String>> for PathsArg {
    const ID: &str = "path(s)";
    const LONG: &str = "path";
    const SHORT: char = 'p';
    const HELP: &str = "one or more file (or directory) path(s)";
    const REQUIRED: bool = true;
    const ACTION: ArgAction = ArgAction::Append;

    fn parse(matches: &clap::ArgMatches) -> Result<Vec<String>, DgetError> {
        let paths = matches.try_get_many::<String>(Self::ID)?;

        let Some(paths) = paths else {
            return Err(RegisterCommandError(RegisterCommandErrorKind::NoPathsGiven));
        };

        Ok(paths.map(|s| s.to_string()).collect())
    }
}
