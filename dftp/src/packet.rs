use crate::header::Header;
use crate::payload::Payload;

pub struct Packet {
    header: Header,
    payload: Payload,
}
