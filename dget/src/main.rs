use crate::commands::register_command::{self, REGISTER_COMMAND_NAME};
mod commands;
mod core;

fn main() {
    let cli = commands::root_command();

    let matches = cli.get_matches();

    match matches.subcommand() {
        Some((REGISTER_COMMAND_NAME, matches)) => {
            let _ = register_command::parse_register_command(matches).unwrap();
        }
        _ => todo!(),
    }
}
