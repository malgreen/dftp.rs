use clap::{Arg, ArgMatches, Command};
use dftp::file::file_type::FileType;

use crate::{
    core::query::Query,
    error::{DgetError, QueryCommandErrorKind},
    traits::CliCommand,
};

pub struct QueryCommand;

impl QueryCommand {
    const IP_ARG_ID: &str = "ip";
    fn build_ip_arg() -> Arg {
        Arg::new(Self::IP_ARG_ID)
            .help("The IP of the peer to be queried")
            .required(true)
    }
    fn parse_ip_arg(matches: &ArgMatches) -> Result<String, DgetError> {
        let ip = matches.try_get_one::<String>(Self::IP_ARG_ID)?;
        match ip {
            Some(ip) => Ok(ip.to_string()),
            None => Err(DgetError::QueryCommandError(
                QueryCommandErrorKind::MissingIpArg,
            )),
        }
    }

    const FILE_NAME_ARG_ID: &str = "name";
    const FILE_NAME_ARG_LONG: &str = "name";
    const FILE_NAME_ARG_SHORT: char = 'n';
    fn build_file_name_arg() -> Arg {
        Arg::new(Self::FILE_NAME_ARG_ID)
            .help("file name")
            .long(Self::FILE_NAME_ARG_LONG)
            .short(Self::FILE_NAME_ARG_SHORT)
    }
    fn parse_file_name_arg(matches: &ArgMatches) -> Result<String, DgetError> {
        let file_name = matches.try_get_one::<String>(Self::FILE_NAME_ARG_ID)?;
        match file_name {
            Some(file_name) => Ok(file_name.to_string()),
            None => Ok("*".to_string()),
        }
    }

    const FILE_TYPE_ARG_ID: &str = "type";
    const FILE_TYPE_ARG_LONG: &str = "type";
    const FILE_TYPE_ARG_SHORT: char = 't';
    fn build_file_type_arg() -> Arg {
        Arg::new(Self::FILE_TYPE_ARG_ID)
            .help("file type")
            .long(Self::FILE_TYPE_ARG_LONG)
            .short(Self::FILE_TYPE_ARG_SHORT)
    }
    fn parse_file_type_arg(matches: &ArgMatches) -> Result<FileType, DgetError> {
        let Some(file_type_string) = matches.try_get_one::<String>(Self::FILE_TYPE_ARG_ID)? else {
            return Ok(FileType::Any);
        };

        let Ok(file_type) = FileType::try_from(file_type_string.as_str()) else {
            return Err(DgetError::QueryCommandError(
                QueryCommandErrorKind::UnknownFileTypeArg,
            ));
        };

        Ok(file_type)
    }
}

impl CliCommand for QueryCommand {
    const NAME: &str = "query";

    const ALIAS: &str = "q";

    fn build_command() -> Command {
        Command::new(Self::NAME)
            .alias(Self::ALIAS)
            // .subcommand_required(true)
            .arg_required_else_help(true)
            .arg(Self::build_ip_arg())
            .arg(Self::build_file_name_arg())
            .arg(Self::build_file_type_arg())
    }

    fn parse_command(matches: &ArgMatches) -> Result<(), DgetError> {
        let ip_arg = Self::parse_ip_arg(matches)?;
        let file_name_arg = Self::parse_file_name_arg(matches)?;
        let file_type_arg = Self::parse_file_type_arg(matches)?;

        let mut query = Query::new(&ip_arg, &file_name_arg, file_type_arg)?;

        query.waiting_to_request = true;
        query.to_file()?;
        // TODO: watch file for changes and show when result is there
        Ok(())
    }
}
