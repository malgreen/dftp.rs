use std::{net::IpAddr, str::FromStr};

use clap::{Arg, ArgAction, Command};
use dftp::file::file_id::FileId;

use crate::{
    core::transfer::Transfer,
    error::{DgetError, TransferCommandErrorKind},
    traits::{CliArg, CliCommand},
};

pub struct TransferCommand;

impl CliCommand for TransferCommand {
    const NAME: &str = "transfer";
    const ALIAS: &str = "t";

    fn build() -> clap::Command {
        Command::new(Self::NAME)
            .alias(Self::ALIAS)
            .arg_required_else_help(true)
            .arg(FileIdArg::build())
            .arg(FromIpAddrsArg::build())
            .arg(ToIpAddrsArg::build())
    }

    fn parse(matches: &clap::ArgMatches) -> Result<(), DgetError> {
        let file_id_arg = FileIdArg::parse(&matches)?;
        println!("{}", const_hex::encode(file_id_arg));
        let senders = FromIpAddrsArg::parse(&matches)?;
        let receivers = ToIpAddrsArg::parse(&matches)?;

        let transfer = Transfer::new(file_id_arg, senders, receivers, 16)?;
        
        

        // 1. send a FileSenderRequest to first sender
        // 2. if needed: first sender forwards FileSenderRequest and waits for responses
        // 3. first sender sends a FileReceiverRequest to first receiver

        Ok(())
    }
}

struct FileIdArg;
impl CliArg<FileId> for FileIdArg {
    const ID: &str = "file_id";
    const LONG: &str = "id";
    const SHORT: char = 'i';
    const HELP: &str = "the file id";
    const REQUIRED: bool = true;

    fn parse(matches: &clap::ArgMatches) -> Result<FileId, DgetError> {
        let Some(file_id_string) = matches.try_get_one::<String>(Self::ID)? else {
            return Err(DgetError::TransferCommandError(
                TransferCommandErrorKind::MissingFileIdArg,
            ));
        };

        let file_id_bytes = const_hex::decode(file_id_string)?;
        if file_id_bytes.len() != size_of::<FileId>() {
            return Err(DgetError::TransferCommandError(
                TransferCommandErrorKind::InvalidFileIdHex,
            ));
        }

        let mut file_id: FileId = [0u8; 32];
        for (i, &byte) in file_id_bytes.iter().enumerate() {
            file_id[i] = byte;
        }

        Ok(file_id)
    }
}

struct FromIpAddrsArg;
impl CliArg<Vec<IpAddr>> for FromIpAddrsArg {
    const ID: &str = "from";
    const LONG: &str = "from";
    const SHORT: char = 'f';
    const HELP: &str = "ip addresses for sending peers";
    const REQUIRED: bool = true;
    const ACTION: ArgAction = ArgAction::Append;

    fn parse(matches: &clap::ArgMatches) -> Result<Vec<IpAddr>, DgetError> {
        parse_ip_address_vec_arg(&matches, &Self::ID)
    }
}

struct ToIpAddrsArg;
impl CliArg<Vec<IpAddr>> for ToIpAddrsArg {
    const ID: &str = "to";
    const LONG: &str = "to";
    const SHORT: char = 't';
    const HELP: &str = "ip addresses for receiving peers";
    const REQUIRED: bool = true;
    const ACTION: ArgAction = ArgAction::Append;

    fn parse(matches: &clap::ArgMatches) -> Result<Vec<IpAddr>, DgetError> {
        parse_ip_address_vec_arg(&matches, &Self::ID)
    }
}

fn parse_ip_address_vec_arg(
    matches: &clap::ArgMatches,
    arg_id: &str,
) -> Result<Vec<IpAddr>, DgetError> {
    let Some(ip_addr_strings) = matches.try_get_many::<String>(arg_id)? else {
        // TODO
        return Err(DgetError::TransferCommandError(
            TransferCommandErrorKind::MissingFileIdArg,
        ));
    };

    let mut ip_addrs = vec![];
    for ip_addr_string in ip_addr_strings {
        ip_addrs.push(IpAddr::from_str(&ip_addr_string)?);
    }
    Ok(ip_addrs)
}
