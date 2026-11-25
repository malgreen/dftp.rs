use std::fs::read_dir;

use clap::Command;

use crate::{
    core::{paths::Paths, transfer::Transfer},
    traits::{CliCommand, FileSerializable},
};

pub struct StatusCommand;

impl CliCommand for StatusCommand {
    const NAME: &str = "status";
    const ALIAS: &str = "ls";

    fn build() -> clap::Command {
        Command::new(Self::NAME)
            .alias(Self::ALIAS)
            .arg_required_else_help(false)
    }

    fn parse(_: &clap::ArgMatches) -> Result<(), crate::error::DgetError> {
        let paths = Paths::new()?;
        println!("SESSION ID ---- FILE ID ---- DOWNLOADED CHUNKS / TOTAL CHUNKS ---- STATUS");
        for file in read_dir(paths.transfer_dir_path)? {
            let file = match file {
                Ok(f) => f,
                Err(e) => {
                    println!("ERROR: ReadDir file error: {e}");
                    continue;
                }
            };

            let Ok(transfer) = Transfer::from_file_path(&file.path()) else {
                continue;
            };

            let mut status = "\x1b[42mACTIVE:\x1b[m Ok"; // green background
            if transfer.senders.len() < 1 {
                status = "\x1b[41mINACTIVE:\x1b[m Not enough senders"; // red background
            } else if transfer.done {
                status = "\x1b[44mDONE\x1b[m"; // blue background
            }
            // TODO: this is not properly formatted
            println!(
                "{} ---- {} ---- {}/{} ---- {}",
                const_hex::encode(transfer.session_id),
                const_hex::encode(transfer.file_id),
                transfer.downloaded_chunk_indices.len(),
                transfer.total_chunk_indices.len(),
                status,
            )
        }
        Ok(())
    }
}
