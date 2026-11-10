use crate::error::DgetError;

pub trait CliCommand {
    const NAME: &str;
    const ALIAS: &str;
    fn build_command() -> clap::Command;
    fn parse_command(matches: &clap::ArgMatches) -> Result<(), DgetError>;
}
