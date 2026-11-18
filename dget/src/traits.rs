use std::{
    fs::OpenOptions,
    io::{Read, Write},
    path::Path,
};

use serde::{Serialize, de::DeserializeOwned};

use crate::error::DgetError::{self, DeserializeError};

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

pub trait FileSerializable {
    fn to_file_path(&self, file_path: &Path) -> Result<(), DgetError>
    where
        Self: Serialize,
    {
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(file_path)?;

        let toml_string = toml::to_string(&self)?;

        file.lock()?;
        file.set_len(0)?;
        file.write_all(toml_string.as_bytes())?;
        file.unlock()?;

        Ok(())
    }

    fn from_file_path(file_path: &Path) -> Result<Self, DgetError>
    where
        Self: DeserializeOwned,
    {
        let mut file = OpenOptions::new()
            .read(true)
            .write(false)
            .create(false)
            .open(file_path)?;

        let mut file_text = String::new();

        file.lock()?;
        file.read_to_string(&mut file_text)?;
        file.unlock()?;

        let t = match toml::from_str::<Self>(&file_text) {
            Ok(t) => Ok(t),
            Err(e) => Err(DeserializeError(e)),
        };

        t
    }
}
