use crc::Crc;

use crate::{
    constants::{CRC_8_ALGORITHM, CRC_32_ALGORIHM},
    packet::payload::Payload,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Header {
    pub header_checksum: u8,
    pub payload_code: u8,
    pub payload_length: u16,
    pub payload_checksum: u32,
}

impl Header {
    pub fn for_payload(payload: &Payload, payload_buffer: &[u8]) -> Header {
        let payload_code = u8::from(payload); // TODO: test

        let payload_length = payload_buffer.len() as u16;

        let crc_32 = Crc::<u32>::new(CRC_32_ALGORIHM);
        let payload_checksum = crc_32.checksum(payload_buffer);

        let crc_8 = Crc::<u8>::new(CRC_8_ALGORITHM);
        let mut header_checksum_digest = crc_8.digest();
        header_checksum_digest.update(&[payload_code]);
        header_checksum_digest.update(&payload_length.to_le_bytes());
        header_checksum_digest.update(&payload_checksum.to_le_bytes());
        let header_checksum = header_checksum_digest.finalize();

        Header {
            header_checksum,
            payload_code,
            payload_length,
            payload_checksum,
        }
    }
}

#[cfg(test)]
mod tests {}
