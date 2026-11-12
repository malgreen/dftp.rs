use core::fmt::Display;

use crc::Crc;

use crate::{
    constants::{CRC_8_ALGORITHM, CRC_32_ALGORIHM},
    payload::Payload,
    traits::ByteSerializable,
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

    pub fn compute_header_bytes_checksum(header_bytes: &[u8]) -> Result<u8, HeaderError> {
        if header_bytes.len() < size_of::<Header>() {
            return Err(HeaderError {
                kind: HeaderErrorKind::HeaderBufferTooSmall,
            });
        }
        let crc_8 = Crc::<u8>::new(CRC_8_ALGORITHM);
        let mut actual_header_checksum_digest = crc_8.digest();
        actual_header_checksum_digest.update(&header_bytes[1..2]);
        actual_header_checksum_digest.update(&header_bytes[2..4]);
        actual_header_checksum_digest.update(&header_bytes[4..8]);
        Ok(actual_header_checksum_digest.finalize())
    }

    pub fn is_header_checksum_correct(header_buffer: &[u8]) -> Result<bool, HeaderError> {
        let actual_header_checksum = Header::compute_header_bytes_checksum(header_buffer)?;

        let expected_header_checksum = header_buffer[0];

        Ok(expected_header_checksum == actual_header_checksum)
    }
}

impl ByteSerializable<Self, HeaderError> for Header {
    fn size_in_bytes(&self) -> usize {
        size_of::<u8>() + size_of::<u8>() + size_of::<u16>() + size_of::<u32>()
    }

    fn to_bytes_buffer(&self, buffer: &mut [u8]) -> Result<(), HeaderError> {
        if buffer.len() != self.size_in_bytes() {
            return Err(HeaderError {
                kind: HeaderErrorKind::SerializationBufferWrongLength,
            });
        }

        let mut idx = 0;

        buffer[idx] = self.header_checksum;
        idx += 1;

        buffer[idx] = self.payload_code;
        idx += 1;

        for byte in self.payload_length.to_le_bytes() {
            buffer[idx] = byte;
            idx += 1;
        }

        for byte in self.payload_checksum.to_le_bytes() {
            buffer[idx] = byte;
            idx += 1;
        }

        Ok(())
    }

    fn from_bytes(buffer: &[u8]) -> Result<Header, HeaderError> {
        let mut idx = 0;

        if !Header::is_header_checksum_correct(buffer)? {
            return Err(HeaderError {
                kind: HeaderErrorKind::WrongHeaderChecksum,
            });
        }

        let Some(&header_checksum) = buffer.get(idx) else {
            return Err(HeaderError {
                kind: HeaderErrorKind::DeserializationHeaderChecksumMisformed,
            });
        };
        idx += size_of_val(&header_checksum);

        let Some(&payload_code) = buffer.get(idx) else {
            return Err(HeaderError {
                kind: HeaderErrorKind::DeserializationPayloadCodeMisformed,
            });
        };
        idx += size_of_val(&payload_code);

        let mut payload_length_bytes = [0u8; size_of::<u16>()];
        let Some(payload_length_bytes_ref) =
            buffer.get(idx..idx + size_of_val(&payload_length_bytes))
        else {
            return Err(HeaderError {
                kind: HeaderErrorKind::DeserializationPayloadLengthMisformed,
            });
        };
        for i in 0..payload_length_bytes.len() {
            payload_length_bytes[i] = payload_length_bytes_ref[i];
        }
        let payload_length = u16::from_le_bytes(payload_length_bytes);
        idx += size_of_val(&payload_length);

        let mut payload_checksum_bytes = [0u8; size_of::<u32>()];
        let Some(payload_checksum_bytes_ref) =
            buffer.get(idx..idx + size_of_val(&payload_checksum_bytes))
        else {
            return Err(HeaderError {
                kind: HeaderErrorKind::DeserializationPayloadChecksumMisformed,
            });
        };
        for i in 0..payload_checksum_bytes.len() {
            payload_checksum_bytes[i] = payload_checksum_bytes_ref[i];
        }
        let payload_checksum = u32::from_le_bytes(payload_checksum_bytes);
        //idx += size_of_val(&payload_checksum);

        Ok(Header {
            header_checksum,
            payload_code,
            payload_length,
            payload_checksum,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum HeaderErrorKind {
    WrongHeaderChecksum,
    WrongPayloadChecksum,
    HeaderBufferTooSmall,
    SerializationBufferWrongLength,
    DeserializationBufferWrongLength,
    DeserializationHeaderChecksumMisformed,
    DeserializationPayloadCodeMisformed,
    DeserializationPayloadLengthMisformed,
    DeserializationPayloadChecksumMisformed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeaderError {
    pub kind: HeaderErrorKind,
}

impl Display for HeaderError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Header Error: {:?}", self.kind)
    }
}

#[cfg(test)]
mod tests {}
