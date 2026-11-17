use std::{
    net::IpAddr,
    sync::mpsc::{self},
    thread::{self},
    time::Duration,
};

use clap::{Arg, ArgMatches, Command};
use dftp::{file::file_type::FileType, payload::file_query::FileQueryResponse};
use log::warn;
use notify::RecursiveMode;
use notify_debouncer_mini::new_debouncer;

use crate::{
    core::query::Query,
    error::{
        DgetError::{self},
        QueryCommandErrorKind::{self},
    },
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

    fn pretty_print_response(peer_addr: &IpAddr, response: &FileQueryResponse) {
        print!(
            "
Query Results from {}
    length: {}
NAME -- TYPE -- SIZE -- ID\n",
            peer_addr, response.query_results_length
        );
        for result in &response.query_results {
            println!(
                "{} -- {:?} -- {}b -- {}",
                result.file_name,
                result.file_type,
                result.file_size,
                const_hex::encode(result.file_id)
            )
        }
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

        let (tx, rx) = mpsc::channel();

        let mut debouncer = new_debouncer(Duration::from_millis(100), tx).expect("asd"); // TODO

        let query_file_path = Query::get_file_path_from_query_id(&query.request.query_id)?;

        debouncer
            .watcher()
            .watch(&query_file_path, RecursiveMode::Recursive)
            .expect("msg"); // TODO

        let mut done = false;
        let mut sent_request = !query.waiting_to_request;
        // let spinner = "|";
        while !done {
            let msg = if !sent_request {
                "\rSending request..."
            } else {
                "\rWaiting for response..."
            };
            print!("{msg}");

            match rx.try_recv() {
                Ok(events) => {
                    let events = events.unwrap(); // TODO
                    for event in events {
                        let Some(file_name_str) =
                            event.path.file_name().unwrap_or_default().to_str()
                        else {
                            warn!("{:?} contains invalid unicode", event.path.file_name());
                            continue;
                        };
                        if file_name_str
                            != Query::get_file_name_from_query_id(&query.request.query_id).as_str()
                        {
                            warn!("{:?} is not {:?}", event.path.file_name(), file_name_str);
                            continue;
                        }
                        let deserialized_query = Query::from_file_path(&event.path)?;

                        sent_request = !deserialized_query.waiting_to_request;
                        if !query.waiting_for_response
                            && let Some(response) = deserialized_query.response
                        {
                            QueryCommand::pretty_print_response(
                                &deserialized_query.peer_ip_address,
                                &response,
                            );
                            done = true;
                        }
                    }
                }
                Err(err) => match err {
                    std::sync::mpsc::TryRecvError::Empty => {
                        thread::sleep(Duration::from_millis(50));
                    }
                    std::sync::mpsc::TryRecvError::Disconnected => todo!(),
                },
            }
        }

        Ok(())
    }
}
