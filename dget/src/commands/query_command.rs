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
    traits::{CliArg, CliCommand},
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

struct IpArg;
impl CliArg<String> for IpArg {
    const ID: &str = "ip";
    const LONG: &str = "ip";
    const SHORT: char = 'i';

    fn build() -> clap::Arg {
        Arg::new(Self::ID)
            .help("The IP of the peer to be queried")
            .required(true)
    }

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

    fn build() -> clap::Arg {
        Arg::new(Self::ID)
            .help("file name")
            .long(Self::LONG)
            .short(Self::SHORT)
    }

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

    fn build() -> clap::Arg {
        Arg::new(Self::ID)
            .help("file type")
            .long(Self::LONG)
            .short(Self::SHORT)
    }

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
