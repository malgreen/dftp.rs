use core::fmt::Display;

use crate::header::{Header, HeaderError};
use crate::payload::chunk_transfer::ChunkTransferError;
use crate::payload::file_query::FileQueryError;
use crate::payload::file_receiver::FileReceiverError;
use crate::payload::file_sender::FileSenderError;
use crate::payload::{Payload, PayloadError};
use crate::traits::{ByteSerializable, ByteSerializableError};

pub struct Packet {
    pub header: Header,
    pub payload: Payload,
}

impl Packet {
    fn payload_size(&self) -> usize {
        match &self.payload {
            Payload::Ack => 0,
            Payload::Nack => 0,
            Payload::FileQueryRequest(file_query_request) => file_query_request.size_in_bytes(),
            Payload::FileQueryResponseOk(file_query_response) => {
                file_query_response.size_in_bytes()
            }
            Payload::FileQueryResponseDeniedUnknown(query_id) => query_id.size_in_bytes(),
            Payload::FileQueryResponseDeniedTooManyResults(query_id) => query_id.size_in_bytes(),
            Payload::FileSenderRequest(file_sender_request) => file_sender_request.size_in_bytes(),
            Payload::FileSenderResponseOk(session_id) => session_id.size_in_bytes(),
            Payload::FileSenderResponseDeniedUnknown(session_id) => session_id.size_in_bytes(),
            Payload::FileSenderResponseDeniedUnknownFileId(session_id) => {
                session_id.size_in_bytes()
            }
            Payload::FileSenderResponseDeniedFileHashTreeTooBig(session_id) => {
                session_id.size_in_bytes()
            }
            Payload::FileReceiverRequest(file_receiver_request) => {
                file_receiver_request.size_in_bytes()
            }
            Payload::FileReceiverResponseOk(session_id) => session_id.size_in_bytes(),
            Payload::FileReceiverResponseDeniedUnknown(session_id) => session_id.size_in_bytes(),
            Payload::ChunkTransferRequest(chunk_transfer_request) => {
                chunk_transfer_request.size_in_bytes()
            }
            Payload::ChunkTransferResponseOk(chunk_transfer_response) => {
                chunk_transfer_response.size_in_bytes()
            }
            Payload::ChunkTransferResponseDeniedUnknown(session_id) => session_id.size_in_bytes(),
        }
    }
}

impl ByteSerializable<Self, PacketError> for Packet {
    fn size_in_bytes(&self) -> usize {
        self.header.size_in_bytes() + self.payload_size()
    }

    fn to_bytes_buffer(&self, buffer: &mut [u8]) -> Result<(), PacketError> {
        if buffer.len() != self.size_in_bytes() {
            return Err(PacketError {
                kind: PacketErrorKind::SerializationBufferWrongLength,
            });
        }
        let header_size = self.header.size_in_bytes();
        if self
            .header
            .to_bytes_buffer(&mut buffer[0..header_size])
            .is_err()
        {
            return Err(PacketError {
                kind: PacketErrorKind::SerializationBufferWrongLength,
            });
        }

        match &self.payload {
            Payload::Ack => {}
            Payload::Nack => {}
            Payload::FileQueryRequest(file_query_request) => {
                file_query_request.to_bytes_buffer(&mut buffer[header_size..])?
            }
            Payload::FileQueryResponseOk(file_query_response) => {
                file_query_response.to_bytes_buffer(&mut buffer[header_size..])?
            }
            Payload::FileQueryResponseDeniedUnknown(query_id) => {
                query_id.to_bytes_buffer(&mut buffer[header_size..])?
            }
            Payload::FileQueryResponseDeniedTooManyResults(query_id) => {
                query_id.to_bytes_buffer(&mut buffer[header_size..])?
            }
            Payload::FileSenderRequest(file_sender_request) => {
                file_sender_request.to_bytes_buffer(&mut buffer[header_size..])?
            }
            Payload::FileSenderResponseOk(session_id) => {
                session_id.to_bytes_buffer(&mut buffer[header_size..])?
            }
            Payload::FileSenderResponseDeniedUnknown(session_id) => {
                session_id.to_bytes_buffer(&mut buffer[header_size..])?
            }
            Payload::FileSenderResponseDeniedUnknownFileId(session_id) => {
                session_id.to_bytes_buffer(&mut buffer[header_size..])?
            }
            Payload::FileSenderResponseDeniedFileHashTreeTooBig(session_id) => {
                session_id.to_bytes_buffer(&mut buffer[header_size..])?
            }
            Payload::FileReceiverRequest(file_receiver_request) => {
                file_receiver_request.to_bytes_buffer(&mut buffer[header_size..])?
            }
            Payload::FileReceiverResponseOk(session_id) => {
                session_id.to_bytes_buffer(&mut buffer[header_size..])?
            }
            Payload::FileReceiverResponseDeniedUnknown(session_id) => {
                session_id.to_bytes_buffer(&mut buffer[header_size..])?
            }
            Payload::ChunkTransferRequest(chunk_transfer_request) => {
                chunk_transfer_request.to_bytes_buffer(&mut buffer[header_size..])?
            }
            Payload::ChunkTransferResponseOk(chunk_transfer_response) => {
                chunk_transfer_response.to_bytes_buffer(&mut buffer[header_size..])?
            }
            Payload::ChunkTransferResponseDeniedUnknown(session_id) => {
                session_id.to_bytes_buffer(&mut buffer[header_size..])?
            }
        };

        Ok(())
    }

    fn from_bytes(buffer: &[u8]) -> Result<Self, PacketError> {
        let Some(header_bytes) = buffer.get(0..size_of::<Header>()) else {
            return Err(PacketError {
                kind: PacketErrorKind::DeserializationBufferSmallerThanHeader,
            });
        };

        let expected_header_checksum = header_bytes[0];
        let actual_header_checksum = Header::compute_header_bytes_checksum(header_bytes)?;
        if expected_header_checksum != actual_header_checksum {
            return Err(PacketError {
                kind: PacketErrorKind::WrongHeaderChecksum(
                    expected_header_checksum,
                    actual_header_checksum,
                ),
            });
        }

        let header = Header::from_bytes(header_bytes)?;

        let payload_bytes_option = buffer.get(size_of::<Header>()..);

        let payload_bytes_len = payload_bytes_option.unwrap_or(&[]).len();

        let payload_bytes = match (
            Payload::does_code_imply_content(header.payload_code)?,
            payload_bytes_len > 0,
        ) {
            (true, true) => payload_bytes_option.unwrap(), // fine
            (true, false) => {
                // need payload content but it isn't there
                return Err(PacketError {
                    kind: PacketErrorKind::HeaderImpliesContentButPayloadContentMissing,
                });
            }
            (false, true) => {
                // does not need payload content, but something is there
                return Err(PacketError {
                    kind: PacketErrorKind::HeaderDoesNotImplyContentButPayloadContentPresent,
                });
            }
            (false, false) => &[], // fine
        };

        if payload_bytes.len() != header.payload_length as usize {
            return Err(PacketError {
                kind: PacketErrorKind::HeaderWrongPayloadLength(
                    payload_bytes.len(),
                    header.payload_length as usize,
                ),
            });
        }

        let actual_payload_checksum = Payload::compute_payload_bytes_checksum(payload_bytes);
        if header.payload_checksum != actual_payload_checksum {
            return Err(PacketError {
                kind: PacketErrorKind::WrongPayloadChecksum(
                    header.payload_checksum,
                    actual_payload_checksum,
                ),
            });
        };

        let payload = Payload::from_code(header.payload_code, payload_bytes)?;

        Ok(Packet { header, payload })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PacketErrorKind {
    Unknown,
    HeaderChecksumMisformed,
    WrongHeaderChecksum(u8, u8),
    WrongPayloadChecksum(u32, u32),
    SerializationBufferWrongLength,
    DeserializationBufferSmallerThanHeader,
    HeaderImpliesContentButPayloadContentMissing,
    HeaderDoesNotImplyContentButPayloadContentPresent,
    HeaderWrongPayloadLength(usize, usize),
    HeaderError(HeaderError),
    PayloadError(PayloadError),
    ByteSerializableError(ByteSerializableError),
}

#[derive(Debug)]
pub struct PacketError {
    pub kind: PacketErrorKind,
}

impl Display for PacketError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Packet Error: {:?}", self.kind)
    }
}

impl From<HeaderError> for PacketError {
    fn from(value: HeaderError) -> Self {
        PacketError {
            kind: PacketErrorKind::HeaderError(value),
        }
    }
}

impl From<PayloadError> for PacketError {
    fn from(value: PayloadError) -> Self {
        PacketError {
            kind: PacketErrorKind::PayloadError(value),
        }
    }
}

impl From<FileQueryError> for PacketError {
    fn from(value: FileQueryError) -> Self {
        PacketError {
            kind: PacketErrorKind::PayloadError(PayloadError::FileQueryError(value)),
        }
    }
}

impl From<FileSenderError> for PacketError {
    fn from(value: FileSenderError) -> Self {
        PacketError {
            kind: PacketErrorKind::PayloadError(PayloadError::FileSenderError(value)),
        }
    }
}

impl From<FileReceiverError> for PacketError {
    fn from(value: FileReceiverError) -> Self {
        PacketError {
            kind: PacketErrorKind::PayloadError(PayloadError::FileReceiverError(value)),
        }
    }
}

impl From<ChunkTransferError> for PacketError {
    fn from(value: ChunkTransferError) -> Self {
        PacketError {
            kind: PacketErrorKind::PayloadError(PayloadError::ChunkTransferError(value)),
        }
    }
}

impl From<ByteSerializableError> for PacketError {
    fn from(value: ByteSerializableError) -> Self {
        PacketError {
            kind: PacketErrorKind::ByteSerializableError(value),
        }
    }
}
#[cfg(test)]
mod tests {
    use alloc::string::String;

    use crate::{
        file::file_type::FileType,
        header::Header,
        packet::Packet,
        payload::{Payload, file_query::FileQueryRequest},
        traits::ByteSerializable,
    };

    #[test]
    fn test_packet_with_file_query_request_serialize_and_deserialize_ok() {
        let timestamp = 123456789u64;
        let file_type = FileType::Any;
        let file_name = String::from("AnotherFileNameParameter*");
        let request = FileQueryRequest::new(timestamp, file_type, &file_name).unwrap();

        let mut payload_buffer = vec![0u8; request.size_in_bytes()];
        assert!(request.to_bytes_buffer(&mut payload_buffer).is_ok());

        let payload = Payload::FileQueryRequest(request);

        let header = Header::for_payload(&payload, &payload_buffer);

        let packet = Packet { header, payload };

        let mut packet_buffer = vec![0u8; packet.size_in_bytes()];
        assert!(packet.to_bytes_buffer(&mut packet_buffer).is_ok());

        let deserialized = Packet::from_bytes(&packet_buffer).unwrap();

        assert_eq!(deserialized.header.header_checksum, header.header_checksum);
        assert_eq!(deserialized.header.payload_code, header.payload_code);
        assert_eq!(
            deserialized.header.payload_checksum,
            header.payload_checksum
        );
        assert_eq!(deserialized.header.payload_length, header.payload_length);

        let Payload::FileQueryRequest(deserialized_request) = deserialized.payload else {
            assert!(false, "deserialized payload is not a FileQueryRequest");
            return;
        };

        assert_eq!(deserialized_request.file_type, file_type);
        assert_eq!(deserialized_request.file_name_length, file_name.len() as u8);
        assert_eq!(deserialized_request.file_name, file_name.into_boxed_str());
    }
}
