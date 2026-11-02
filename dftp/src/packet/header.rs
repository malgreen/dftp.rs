use crate::packet::payload::{Payload, PayloadKind};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Header {
    pub header_checksum: u8,
    pub payload_code: u8,
    pub payload_length: u16,
    pub payload_checksum: u32,
}

impl Header {
    // pub fn for_payload(payload_kind: PayloadKind, payload: &Payload) -> Header {
    //     let payload_code = payload_kind as u8;
    //     let payload_length = payload.len() as u16;
    //     let payload_checksum = todo!(); // TODO: CRC-32
    //     let header_checksum = todo!(); // TODO: CRC-8
    // }
}

#[cfg(test)]
mod tests {}
