use std::{
    fs::{OpenOptions, exists},
    io::{Read, Write},
    path::{Path, PathBuf},
};

// TODO: use Rust's OpenOptions instead of some stuff

use serde::{Deserialize, Serialize};

use crate::core::paths::get_register_file_path;

#[derive(Serialize, Deserialize)]
struct Register {
    files: Vec<PathBuf>,       // TODO: should be set
    directories: Vec<PathBuf>, // TODO: should be set
}

impl Register {
    fn from_register_file_path() -> Result<Register, ()> {
        let Some(register_file_path) = get_register_file_path() else {
            return Err(());
        };

        let Ok(register_file_exists) = exists(&register_file_path) else {
            return Err(());
        };

        if !register_file_exists {
            Register {
                files: vec![],
                directories: vec![],
            }
            .to_register_file_path()
            .unwrap();
        }

        let Ok(mut register_file) = OpenOptions::new()
            .read(true)
            .write(false)
            .create(false)
            .open(register_file_path)
        else {
            return Err(());
        };

        let mut file_text = String::new();
        if register_file.read_to_string(&mut file_text).is_err() {
            return Err(());
        }
        let deserialization_result: Result<Register, _> = toml::from_str(file_text.as_str());
        match deserialization_result {
            Ok(deserialized_register) => return Ok(deserialized_register),
            Err(_) => return Err(()),
        }
    }

    fn to_register_file_path(&self) -> Result<(), ()> {
        let Some(register_file_path) = get_register_file_path() else {
            return Err(());
        };

        let Ok(register_file_exists) = exists(&register_file_path) else {
            return Err(());
        };

        let Ok(mut register_file) = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(register_file_path)
        else {
            return Err(());
        };

        let _ = register_file
            .write_all(toml::to_string(&self).unwrap().as_bytes())
            .unwrap();

        Ok(())
    }
}

pub fn add_path_to_register(path: &Path) -> Result<(), ()> {
    let Ok(mut register) = Register::from_register_file_path() else {
        return Err(());
    };

    if path.is_file() {
        register.files.push(path.to_path_buf());
    } else if path.is_dir() {
        register.directories.push(path.to_path_buf());
    } else {
        return Err(());
    }

    register.to_register_file_path().unwrap();

    Ok(())
}

pub fn remove_path_from_register(path: &Path) -> Result<(), ()> {
    // let Ok(mut register) = Register::from_register_file_path() else {
    //     return Err(());
    // };

    // if let Some(found_file) = register.files.iter().find(|f| *f == &path.to_path_buf()) {
    //     register.files.

    //     return Ok(());
    // };

    // if register
    //     .directories
    //     .iter()
    //     .find(|f| *f == &path.to_path_buf())
    //     .is_some()
    // {
    //     return Ok(());
    // }

    Err(())
}
