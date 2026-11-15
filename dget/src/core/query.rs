use std::{
    fs::OpenOptions,
    io::{Read, Write},
    net::IpAddr,
    path::{Path, PathBuf},
    str::FromStr,
    time::{SystemTime, UNIX_EPOCH},
};

use dftp::{
    file::file_type::FileType,
    payload::file_query::{FileQueryRequest, FileQueryResponse, FileQueryResult, QueryId},
};
use fuzzy_matcher::{FuzzyMatcher, skim::SkimMatcherV2};
use serde::{Deserialize, Serialize};

use crate::{
    core::{paths::Paths, register::Register},
    error::DgetError::{self, DeserializeError},
};

#[derive(Serialize, Deserialize)]
pub struct Query {
    pub peer_ip_address: IpAddr,
    pub waiting_to_request: bool,
    pub waiting_to_respond: bool,
    pub waiting_for_response: bool,
    pub request: FileQueryRequest,
    pub response: Option<FileQueryResponse>,
}

impl Query {
    pub fn new(
        peer_ip_address_string: &str,
        file_name_param: &str,
        file_type_param: FileType,
    ) -> Result<Self, DgetError> {
        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
        let request = FileQueryRequest::new(timestamp, file_type_param, &file_name_param)?;
        let peer_ip_address = IpAddr::from_str(peer_ip_address_string)?;
        Ok(Self {
            peer_ip_address,
            waiting_to_request: false,
            waiting_to_respond: false,
            waiting_for_response: false,
            request,
            response: None,
        })
    }

    pub fn build_response(&self) -> Result<FileQueryResponse, DgetError> {
        let register = Register::from_register_file_path()?;
        let mut results: Vec<FileQueryResult> = vec![];

        let skim_matcher = SkimMatcherV2::default();

        for file_path in register.files.iter() {
            if !file_path.is_file() {
                println!("WARN: {:?} is not a file", file_path);
                continue;
            }
            let Some(file_name_os_str) = file_path.file_name() else {
                println!("WARN: {:?} does not have a file name", file_path);
                continue;
            };
            let Some(file_name_str) = file_name_os_str.to_str() else {
                println!("WARN: {:?} contains invalid unicode", file_name_os_str);
                continue;
            };

            let mut is_match = false;

            if skim_matcher
                .fuzzy_match(file_name_str, &self.request.file_name)
                .is_some()
            {
                is_match = true;
            }

            let file_type = FileType::from_file_extension(
                file_path
                    .extension()
                    .unwrap_or_default()
                    .to_str()
                    .unwrap_or_default(),
            );

            if file_type == self.request.file_type {
                is_match = true;
            }

            if is_match {
                let mut file = OpenOptions::new()
                    .read(true)
                    .write(false)
                    .create(false)
                    .open(file_path)?;

                let mut file_bytes = vec![];

                file.lock()?;
                file.read_exact(&mut file_bytes)?;
                file.unlock()?;

                let file_type = FileType::from_file_extension(
                    file_path
                        .extension()
                        .unwrap_or_default()
                        .to_str()
                        .unwrap_or_default(),
                );

                let result = FileQueryResult::new(file_name_str, &file_bytes, file_type)?;

                results.push(result);
            }
        }

        Ok(FileQueryResponse::new(self.request.query_id, &results)?)
    }

    pub fn from_file_query_request(
        peer_ip_address_string: &str,
        request: &FileQueryRequest,
    ) -> Result<Self, DgetError> {
        let peer_ip_address = IpAddr::from_str(peer_ip_address_string)?;
        Ok(Self {
            peer_ip_address,
            waiting_to_request: false,
            waiting_to_respond: false,
            waiting_for_response: false,
            request: request.clone(),
            response: None,
        })
    }

    // TODO: from_file_path and to_file_path should be able to be generic functions for any T that impls Serialize, Deserialize
    pub fn from_file_path(file_path: &Path) -> Result<Self, DgetError> {
        let mut file = OpenOptions::new()
            .read(true)
            .write(false)
            .create(false)
            .open(file_path)?;

        let mut file_text = String::new();

        file.lock()?;
        file.read_to_string(&mut file_text)?;
        file.unlock()?;

        match toml::from_str::<Self>(&file_text) {
            Ok(query) => Ok(query),
            Err(e) => Err(DeserializeError(e)),
        }
    }

    pub fn to_file(&self) -> Result<(), DgetError> {
        self.to_file_path(&Self::get_file_path_from_query_id(&self.request.query_id)?)?;
        Ok(())
    }

    pub fn get_file_path_from_query_id(query_id: &QueryId) -> Result<PathBuf, DgetError> {
        let paths = Paths::new()?;
        let file_path = paths
            .query_dir_path
            .join(Self::get_file_name_from_query_id(query_id));

        Ok(file_path)
    }

    pub fn get_file_name_from_query_id(query_id: &QueryId) -> String {
        let query_id_as_string = const_hex::encode(query_id);
        format!("{query_id_as_string}.toml")
    }

    pub fn to_file_path(&self, file_path: &Path) -> Result<(), DgetError> {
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
}
