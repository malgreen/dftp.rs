use crate::error::DgetError;

pub trait CliCommand {
    const NAME: &str;
    const ALIAS: &str;
    // const DESCRIPTION: &str;
    fn build() -> clap::Command;
    fn parse(matches: &clap::ArgMatches) -> Result<(), DgetError>;
}

pub trait CliArg<T> {
    const ID: &str;
    const LONG: &str;
    const SHORT: char;
    fn build() -> clap::Arg;
    fn parse(matches: &clap::ArgMatches) -> Result<T, DgetError>;
}
