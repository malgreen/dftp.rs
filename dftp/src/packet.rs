use crate::packet::header::Header;
use crate::packet::payload::Payload;

pub mod chunk_transfer;
pub mod file_query;
pub mod file_receiver;
pub mod file_sender;
pub mod header;
pub mod payload;

pub struct Packet {
    header: Header,
    payload: Payload,
}
