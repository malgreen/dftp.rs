use alloc::boxed::Box;

use crate::packet::file_query::{QueryId, file_query_result::FileQueryResult};

pub struct FileQueryResponse {
    pub query_id: QueryId,
    pub query_results_length: u8,
    pub query_results: Box<[FileQueryResult]>,
}

impl FileQueryResponse {
//    pub fn new()

//    pub fn serialize(&self, buffer: &[u8])

//    pub fn deserialize(buffer: &[u8]) -> FileQueryResponse
}
