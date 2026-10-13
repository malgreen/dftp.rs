use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Header {
    header_checksum: u8,
    payload_code: u8,
    payload_length: u16,
    payload_checksum: u32,
}

impl Header {
    // for_payload()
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
