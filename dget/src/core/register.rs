use std::{
    collections::HashSet,
    fs::{OpenOptions, exists},
    io::{Read, Write},
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{
    core::paths::get_register_file_path,
    error::{
        DgetError::{self, DeserializeError, RegisterError},
        RegisterErrorKind::{self},
    },
};

#[derive(Serialize, Deserialize)]
pub struct Register {
    pub files: HashSet<PathBuf>,
}

impl Register {
    fn new() -> Self {
        Register {
            files: HashSet::new(),
        }
    }

    pub fn from_register_file_path() -> Result<Self, DgetError> {
        let register_file_path = get_register_file_path()?;

        let register_file_exists = exists(&register_file_path)?;

        if !register_file_exists {
            Register::new().to_register_file_path()?;
        }

        let mut register_file = OpenOptions::new()
            .read(true)
            .write(false)
            .create(false)
            .open(register_file_path)?;

        let mut file_text = String::new();

        register_file.lock()?;
        register_file.read_to_string(&mut file_text)?;
        register_file.unlock()?;

        let deserialization_result: Result<Self, _> = toml::from_str(file_text.as_str());
        match deserialization_result {
            Ok(deserialized_register) => return Ok(deserialized_register),
            Err(e) => return Err(DeserializeError(e)),
        }
    }

    fn to_register_file_path(&self) -> Result<(), DgetError> {
        let register_file_path = get_register_file_path()?;

        let mut register_file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(register_file_path)?;

        let toml_string = toml::to_string(&self)?;

        register_file.lock()?;
        register_file.set_len(0)?; // TODO: do we need to use .flush() also?
        register_file.write_all(toml_string.as_bytes())?;
        register_file.unlock()?;

        Ok(())
    }
    pub fn add_path_to_register(path: &Path) -> Result<(), DgetError> {
        let mut register = Register::from_register_file_path()?;

        if path.is_file() {
            register.files.replace(path.into());
        } else if path.is_dir() {
            todo!();
            // recursively add all files ind to register
        } else {
            return Err(RegisterError(RegisterErrorKind::AddPathIsNotFileOrDir));
        }

        register.to_register_file_path()?;

        Ok(())
    }

    pub fn remove_path_from_register(path: &Path) -> Result<(), DgetError> {
        let mut register = Register::from_register_file_path()?;

        if !register.files.contains(path) {
            return Err(RegisterError(RegisterErrorKind::RemovePathIsNotInRegister));
        }

        register.files.remove(path);
        register.to_register_file_path()?;

        Ok(())
    }
}
