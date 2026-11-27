use std::{
    fs::OpenOptions,
    io::Read,
    net::IpAddr,
    path::PathBuf,
    str::FromStr,
    time::{SystemTime, UNIX_EPOCH},
};

use dftp::{
    file::file_type::FileType,
    payload::{
        Payload,
        file_query::{FileQueryRequest, FileQueryResponse, FileQueryResult, QueryId},
    },
};
use fuzzy_matcher::{FuzzyMatcher, skim::SkimMatcherV2};
use log::{info, warn};
use serde::{Deserialize, Serialize};

use crate::{
    core::{build_packet_for_payload, paths::Paths, register::Register, send_packet_wait_for_ack},
    error::DgetError::{self},
    traits::FileSerializable,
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

impl FileSerializable for Query {}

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
                warn!("{:?} is not a file", file_path);
                continue;
            }
            let Some(file_name_os_str) = file_path.file_name() else {
                warn!("{:?} does not have a file name", file_path);
                continue;
            };
            let Some(file_name_str) = file_name_os_str.to_str() else {
                warn!("{:?} contains invalid unicode", file_name_os_str);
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

            if file_type == self.request.file_type || self.request.file_type == FileType::Any {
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
                file.read_to_end(&mut file_bytes)?;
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

    pub fn from_file_query_request(peer_ip_address: &IpAddr, request: &FileQueryRequest) -> Self {
        Self {
            peer_ip_address: peer_ip_address.clone(),
            waiting_to_request: false,
            waiting_to_respond: false,
            waiting_for_response: false,
            request: request.clone(),
            response: None,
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

    pub fn send_request_if_necessary(&mut self) -> Result<(), DgetError> {
        if !self.waiting_to_request {
            return Ok(());
        }
        let packet = build_packet_for_payload(Payload::FileQueryRequest(self.request.clone()))?;
        info!("sending FileQueryRequest to {}", self.peer_ip_address);
        send_packet_wait_for_ack(&packet, &self.peer_ip_address)?;
        info!("FileQueryRequest to {} sent", self.peer_ip_address);

        self.waiting_to_request = false;
        self.waiting_for_response = true;
        self.to_file()?;

        Ok(())
    }

    pub fn send_response_if_necessary(&mut self) -> Result<(), DgetError> {
        if !self.waiting_to_respond {
            return Ok(());
        }

        let response = self.build_response()?;
        let packet = build_packet_for_payload(Payload::FileQueryResponseOk(response.clone()))?;
        info!("sending FileQueryResponse to {}", self.peer_ip_address);
        send_packet_wait_for_ack(&packet, &self.peer_ip_address)?;
        info!("FileQueryResponse to {} sent", self.peer_ip_address);

        self.response = Some(response);
        self.waiting_to_respond = false;
        self.to_file()?;

        Ok(())
    }
}
