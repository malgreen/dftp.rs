use std::io;

use clap::parser::MatchesError;

use crate::error::DgetError::{DeserializeError, SerializeError};

#[derive(Debug)]
pub enum DgetError {
    IoError(io::Error),
    ClapError(MatchesError),
    SerializeError(toml::ser::Error),
    DeserializeError(toml::de::Error),
    PathError(PathErrorKind),
    RegisterError(RegisterErrorKind),
    RegisterCommandError(RegisterCommandErrorKind),
    ServiceCommandError(ServiceCommandErrorKind),
}

impl From<io::Error> for DgetError {
    fn from(value: io::Error) -> Self {
        DgetError::IoError(value)
    }
}

impl From<MatchesError> for DgetError {
    fn from(value: MatchesError) -> Self {
        DgetError::ClapError(value)
    }
}

impl From<toml::ser::Error> for DgetError {
    fn from(value: toml::ser::Error) -> Self {
        SerializeError(value)
    }
}

impl From<toml::de::Error> for DgetError {
    fn from(value: toml::de::Error) -> Self {
        DeserializeError(value)
    }
}

#[derive(Debug)]
pub enum RegisterCommandErrorKind {
    NoPathsGiven,
    UnicodeError,
    UnknownSubCommand,
}

#[derive(Debug)]
pub enum RegisterErrorKind {
    AddPathIsNotFileOrDir,
    RemovePathIsNotInRegister,
}

#[derive(Debug)]
pub enum PathErrorKind {
    CantGetProjectDirs,
}

#[derive(Debug)]
pub enum ServiceCommandErrorKind {
    UnknownSubCommand,
}
