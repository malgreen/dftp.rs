use std::{
    net::IpAddr,
    sync::mpsc::{self},
    thread::{self},
    time::Duration,
};

use clap::{ArgMatches, Command};
use dftp::{file::file_type::FileType, payload::file_query::FileQueryResponse};
use log::warn;
use notify::RecursiveMode;
use notify_debouncer_full::new_debouncer;

use crate::{
    core::{FS_DEBOUNCE_DURATION, query::Query},
    error::{
        DgetError::{self},
        QueryCommandErrorKind::{self},
    },
    traits::{CliArg, CliCommand, FileSerializable},
};

pub struct QueryCommand;

impl QueryCommand {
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

    fn build() -> Command {
        Command::new(Self::NAME)
            .alias(Self::ALIAS)
            .arg_required_else_help(true)
            .arg(IpArg::build())
            .arg(FileNameArg::build())
            .arg(FileTypeArg::build())
    }

    fn parse(matches: &ArgMatches) -> Result<(), DgetError> {
        let ip_arg = IpArg::parse(&matches)?;
        let file_name_arg = FileNameArg::parse(&matches)?;
        let file_type_arg = FileTypeArg::parse(&matches)?;

        let mut query = Query::new(&ip_arg, &file_name_arg, file_type_arg)?;

        query.waiting_to_request = true;
        query.to_file()?;

        let (tx, rx) = mpsc::channel();

        let mut debouncer = new_debouncer(FS_DEBOUNCE_DURATION, None, tx)
            .expect("should be able to create a new notify debouncer");

        let query_file_path = Query::get_file_path_from_query_id(&query.request.query_id)?;

        debouncer
            .watch(&query_file_path, RecursiveMode::Recursive)
            .expect("should be able to watch the query's file");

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
                    let events = events.expect("should be able to read notify events");
                    for event in events {
                        let Some(event_path) = event.paths.last() else {
                            warn!("No paths for event: {event:?}");
                            continue;
                        };
                        let Some(file_name_str) =
                            event_path.file_name().unwrap_or_default().to_str()
                        else {
                            warn!("{:?} contains invalid unicode", event_path.file_name());
                            continue;
                        };
                        if file_name_str
                            != Query::get_file_name_from_query_id(&query.request.query_id).as_str()
                        {
                            warn!("{:?} is not {:?}", event_path.file_name(), file_name_str);
                            continue;
                        }
                        let deserialized_query = Query::from_file_path(&event_path)?;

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

struct IpArg;
impl CliArg<String> for IpArg {
    const ID: &str = "ip";
    const LONG: &str = "ip";
    const SHORT: char = 'i';
    const HELP: &str = "The ip of the peer to be queried";
    const REQUIRED: bool = true;

    fn parse(matches: &clap::ArgMatches) -> Result<String, DgetError> {
        let ip = matches.try_get_one::<String>(Self::ID)?;
        match ip {
            Some(ip) => Ok(ip.to_string()),
            None => Err(DgetError::QueryCommandError(
                QueryCommandErrorKind::MissingIpArg,
            )),
        }
    }
}

struct FileNameArg;
impl CliArg<String> for FileNameArg {
    const ID: &str = "name";
    const LONG: &str = "name";
    const SHORT: char = 'n';
    const HELP: &str = "file name";
    const REQUIRED: bool = false;

    fn parse(matches: &clap::ArgMatches) -> Result<String, DgetError> {
        let file_name = matches.try_get_one::<String>(Self::ID)?;
        match file_name {
            Some(file_name) => Ok(file_name.to_string()),
            None => Ok("*".to_string()),
        }
    }
}

struct FileTypeArg;
impl CliArg<FileType> for FileTypeArg {
    const ID: &str = "type";
    const LONG: &str = "type";
    const SHORT: char = 't';
    const HELP: &str = "file type";
    const REQUIRED: bool = false;

    fn parse(matches: &clap::ArgMatches) -> Result<FileType, DgetError> {
        let Some(file_type_string) = matches.try_get_one::<String>(Self::ID)? else {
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
