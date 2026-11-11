use clap::ArgMatches;

use crate::error::DgetError;

pub trait CliCommand {
    const NAME: &str;
    const ALIAS: &str;
    fn build_command() -> clap::Command;
    fn parse_command(matches: &clap::ArgMatches) -> Result<(), DgetError>;
}

// struct CliArg<'a, T> {
//     Id: &'a str,
//     Long: &'a str,
//     Short: char,
//     build_fn: fn(&'a ArgMatches) -> T, // maybe Fn instead?
// }
