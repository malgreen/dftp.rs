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
    payload::file_query::{FileQueryRequest, FileQueryResponse},
};
use serde::{Deserialize, Serialize};

use crate::{
    core::paths::Paths,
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
        self.to_file_path(&self.get_file_path_from_query_id()?)?;
        Ok(())
    }

    pub fn get_file_path_from_query_id(&self) -> Result<PathBuf, DgetError> {
        let paths = Paths::new()?;
        let query_id_as_string = const_hex::encode(self.request.query_id);
        let file_path = paths
            .query_dir_path
            .join(format!("{query_id_as_string}.toml"));

        Ok(file_path)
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
