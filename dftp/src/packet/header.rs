use bytemuck::{Pod, Zeroable};

use crate::packet::payload::{Payload, PayloadKind};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Header {
    pub header_checksum: u8,
    pub payload_code: u8,
    pub payload_length: u16, // (de)serialization can use from_be_bytes
    pub payload_checksum: u32,
}

impl Header {
    pub fn for_payload(payload_kind: PayloadKind, payload: &Payload) -> Header {
        let payload_code = payload_kind as u8;
        let payload_length = payload.len() as u16;
        let payload_checksum = todo!(); // TODO: CRC-32
        let header_checksum = todo!(); // TODO: CRC-8
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytemuck::{bytes_of, checked::from_bytes};

    #[test]
    fn bytes_test() {
        let header = Header {
            header_checksum: 123,
            payload_code: 234,
            payload_length: 56789,
            payload_checksum: 67891011,
        };

        let header_bytes = bytes_of(&header);
        let header_deserialized: &Header = from_bytes(header_bytes);

        assert_eq!(header_deserialized.header_checksum, 123);
    }
}
