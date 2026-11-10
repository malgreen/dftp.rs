use std::path::{self};

use clap::{Arg, ArgAction, ArgMatches, Command};

use crate::{
    core::register::Register,
    error::{
        DgetError::{self, RegisterCommandError},
        RegisterCommandErrorKind::{self, UnicodeError, UnknownSubCommand},
    },
};

// TODO: separate out into multiple files?

pub const REGISTER_COMMAND_NAME: &str = "register";

const ADD_SUBCOMMAND_NAME: &str = "add";
const ADD_SUBCOMMAND_SHORT: char = 'a';

const REMOVE_SUBCOMMAND_NAME: &str = "remove";
const REMOVE_SUBCOMMAND_SHORT: char = 'r';

const LIST_SUBCOMMAND_NAME: &str = "list";
const LIST_SUBCOMMAND_SHORT: &str = "ls";

const PATHS_ARG_ID: &str = "path(s)";

// =================== REGISTER ====================
pub fn parse_register_command(matches: &ArgMatches) -> Result<(), DgetError> {
    match matches.subcommand() {
        Some((ADD_SUBCOMMAND_NAME, matches)) => parse_register_add_subcommand(matches)?,
        Some((REMOVE_SUBCOMMAND_NAME, matches)) => parse_register_remove_subcommand(matches)?,
        Some((LIST_SUBCOMMAND_NAME, matches)) => parse_register_list_subcommand(matches)?,
        _ => return Err(RegisterCommandError(UnknownSubCommand)),
    }

    Ok(())
}

pub fn build_register_command() -> Command {
    Command::new(REGISTER_COMMAND_NAME)
        .about("Register files for downloading or uploading")
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(build_register_add_subcommand())
        .subcommand(build_register_remove_subcommand())
        .subcommand(build_register_list_subcommand())
}

// =================== REGISTER::ADD ====================
fn build_register_add_subcommand() -> Command {
    Command::new(ADD_SUBCOMMAND_NAME)
        .short_flag(ADD_SUBCOMMAND_SHORT)
        .arg(build_paths_arg())
        .arg_required_else_help(true)
}

fn parse_register_add_subcommand(matches: &ArgMatches) -> Result<(), DgetError> {
    let path_strs = parse_paths_arg(matches)?;

    for path_str in path_strs {
        Register::add_path_to_register(&path::absolute(path_str)?.to_path_buf())?;
    }
    Ok(())
}

// =================== REGISTER::REMOVE ====================
fn build_register_remove_subcommand() -> Command {
    Command::new(REMOVE_SUBCOMMAND_NAME)
        .short_flag(REMOVE_SUBCOMMAND_SHORT)
        .arg(build_paths_arg())
        .arg_required_else_help(true)
}

fn parse_register_remove_subcommand(matches: &ArgMatches) -> Result<(), DgetError> {
    let path_strs = parse_paths_arg(matches)?;

    for path_str in path_strs {
        Register::remove_path_from_register(&path::absolute(path_str)?.to_path_buf())?;
    }

    Ok(())
}

// =================== REGISTER::REMOVE ====================
fn build_register_list_subcommand() -> Command {
    Command::new(LIST_SUBCOMMAND_NAME).alias(LIST_SUBCOMMAND_SHORT)
}

fn parse_register_list_subcommand(_: &ArgMatches) -> Result<(), DgetError> {
    let register = Register::from_register_file_path()?;

    for file in register.files.into_iter() {
        let Ok(file_string) = file.into_string() else {
            return Err(RegisterCommandError(UnicodeError));
        };
        println!("{file_string}")
    }

    Ok(())
}

// =================== REGISTER::PATHS ====================
fn parse_paths_arg(matches: &ArgMatches) -> Result<Vec<&str>, DgetError> {
    let paths = matches.try_get_many::<String>(PATHS_ARG_ID)?;

    let Some(paths) = paths else {
        return Err(RegisterCommandError(RegisterCommandErrorKind::NoPathsGiven));
    };

    Ok(paths.map(|s| s.as_str()).collect())
}

fn build_paths_arg() -> Arg {
    Arg::new(PATHS_ARG_ID)
        .help("one or more file or directory path(s)")
        .action(ArgAction::Append)
        .required(true)
}
