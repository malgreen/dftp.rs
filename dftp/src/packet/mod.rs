use crate::packet::header::Header;

pub mod header;
pub mod file_query;


pub struct Packet {
    header: Header,
    // payload: Payload
}

