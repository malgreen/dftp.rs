use core::f32::consts::E;
use core::fmt::Display;

use crate::header::Header;
use crate::packet::PacketErrorKind::HeaderDeserializationError;
use crate::payload::Payload;
use crate::payload::file_query::FileQueryError;
use crate::traits::ByteSerializable;

pub struct Packet {
    pub header: Header,
    pub payload: Payload,
}

impl Packet {
    fn payload_size(&self) -> usize {
        match &self.payload {
            Payload::Ack => 0,
            Payload::Nack => 0,
            Payload::FileQueryResponseDeniedUnknown => 0,
            Payload::FileQueryResponseDeniedTooManyResults => 0,
            Payload::FileSenderResponseOk => 0,
            Payload::FileSenderResponseDeniedUnknown => 0,
            Payload::FileReceiverResponseOk => 0,
            Payload::FileReceiverResponseDeniedUnknown => 0,
            Payload::ChunkTransferResponseDeniedUnknown => 0,
            Payload::FileQueryRequest(file_query_request) => file_query_request.serialized_size(),
            Payload::FileQueryResponseOk(file_query_response) => {
                file_query_response.serialized_size()
            }
            Payload::FileSenderRequest(file_sender_request) => {
                file_sender_request.serialized_size()
            }
            Payload::FileReceiverRequest(file_receiver_request) => {
                file_receiver_request.serialized_size()
            }
            Payload::ChunkTransferRequest(chunk_transfer_request) => {
                chunk_transfer_request.serialized_size()
            }
            Payload::ChunkTransferResponseOk(chunk_transfer_response) => {
                chunk_transfer_response.serialized_size()
            }
        }
    }
}

impl ByteSerializable<Self, PacketError> for Packet {
    fn serialized_size(&self) -> usize {
        self.header.serialized_size() + self.payload_size()
    }

    fn serialize(&self, buffer: &mut [u8]) -> Result<(), PacketError> {
        if buffer.len() != self.serialized_size() {
            return Err(PacketError {
                kind: PacketErrorKind::SerializationBufferWrongLength,
            });
        }
        let header_size = self.header.serialized_size();
        if self.header.serialize(&mut buffer[0..header_size]).is_err() {
            return Err(PacketError {
                kind: PacketErrorKind::SerializationBufferWrongLength,
            });
        }

        match &self.payload {
            Payload::Ack => {}
            Payload::Nack => {}
            Payload::FileQueryRequest(file_query_request) => {
                if file_query_request
                    .serialize(&mut buffer[header_size..])
                    .is_err()
                {
                    return Err(PacketError {
                        kind: PacketErrorKind::FileQueryRequestSerializationError,
                    });
                }
            }
            Payload::FileQueryResponseOk(file_query_response) => {
                if file_query_response
                    .serialize(&mut buffer[header_size..])
                    .is_err()
                {
                    return Err(PacketError {
                        kind: PacketErrorKind::FileQueryResponseOkSerializationError,
                    });
                }
            }
            Payload::FileQueryResponseDeniedUnknown => {}
            Payload::FileQueryResponseDeniedTooManyResults => {}
            Payload::FileSenderRequest(file_sender_request) => {
                if file_sender_request
                    .serialize(&mut buffer[header_size..])
                    .is_err()
                {
                    return Err(PacketError {
                        kind: PacketErrorKind::FileSenderRequestSerializationError,
                    });
                }
            }
            Payload::FileSenderResponseOk => {}
            Payload::FileSenderResponseDeniedUnknown => {}
            Payload::FileReceiverRequest(file_receiver_request) => {
                if file_receiver_request
                    .serialize(&mut buffer[header_size..])
                    .is_err()
                {
                    return Err(PacketError {
                        kind: PacketErrorKind::FileReceiverRequestSerializationError,
                    });
                }
            }
            Payload::FileReceiverResponseOk => {}
            Payload::FileReceiverResponseDeniedUnknown => {}
            Payload::ChunkTransferRequest(chunk_transfer_request) => {
                if chunk_transfer_request
                    .serialize(&mut buffer[header_size..])
                    .is_err()
                {
                    return Err(PacketError {
                        kind: PacketErrorKind::ChunkTransferRequestSerializationError,
                    });
                }
            }
            Payload::ChunkTransferResponseOk(chunk_transfer_response) => {
                if chunk_transfer_response
                    .serialize(&mut buffer[header_size..])
                    .is_err()
                {
                    return Err(PacketError {
                        kind: PacketErrorKind::ChunkTransferResponseOkSerializationError,
                    });
                }
            }
            Payload::ChunkTransferResponseDeniedUnknown => {}
        };

        Ok(())
    }

    fn deserialize(buffer: &[u8]) -> Result<Self, PacketError> {
        let Ok(header) = Header::deserialize(&buffer[0..size_of::<Header>()]) else {
            return Err(PacketError {
                kind: HeaderDeserializationError,
            });
        };

        let Ok(payload) = match header.payload_code {
            
        };

        Ok(Packet { header, payload: todo!() })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PacketErrorKind {
    Unknown,
    SerializationBufferWrongLength,
    HeaderSerializationError,
    FileQueryRequestSerializationError,
    FileQueryResponseOkSerializationError,
    FileSenderRequestSerializationError,
    FileReceiverRequestSerializationError,
    ChunkTransferRequestSerializationError,
    ChunkTransferResponseOkSerializationError,
    HeaderDeserializationError,
}

#[derive(Debug)]
pub struct PacketError {
    pub kind: PacketErrorKind,
}

impl Display for PacketError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Header Error: {:?}", self.kind)
    }
}

#[cfg(test)]
mod tests {}
