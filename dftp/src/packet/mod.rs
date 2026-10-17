use crate::packet::header::Header;
use crate::packet::payload::Payload;

pub mod file_query;
pub mod header;
pub mod payload;

pub struct Packet {
    header: Header,
    payload: Payload,
}
