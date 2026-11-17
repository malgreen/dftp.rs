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
    const HELP: &str;
    const REQUIRED: bool;
    const ACTION: clap::ArgAction = clap::ArgAction::Set;

    fn build() -> clap::Arg {
        clap::Arg::new(Self::ID)
            .long(Self::LONG)
            .short(Self::SHORT)
            .help(Self::HELP)
            .action(Self::ACTION)
            .required(Self::REQUIRED)
    }
    fn parse(matches: &clap::ArgMatches) -> Result<T, DgetError>;
}
