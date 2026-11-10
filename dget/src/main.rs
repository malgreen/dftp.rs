use crate::{
    commands::register_command::{self, REGISTER_COMMAND_NAME},
    error::DgetError,
};
mod commands;
mod core;
mod error;

fn main() {
    let cli = commands::root_command();

    let matches = cli.get_matches();
    let result: Result<_, DgetError>;

    match matches.subcommand() {
        Some((REGISTER_COMMAND_NAME, matches)) => {
            result = register_command::parse_register_command(matches);
        }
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
        },
    }
}
