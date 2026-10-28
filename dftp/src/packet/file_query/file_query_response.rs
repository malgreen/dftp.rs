use alloc::boxed::Box;

use crate::packet::file_query::{QueryId, file_query_result::FileQueryResult};

pub struct FileQueryResponse {
    pub query_id: QueryId,
    pub query_results_length: u8,
    pub query_results: Box<[FileQueryResult]>,
}
