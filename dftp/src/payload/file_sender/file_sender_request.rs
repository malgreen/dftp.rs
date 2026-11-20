use alloc::{boxed::Box, vec::Vec};

use crate::{
    constants::{MAX_RECEIVERS, MAX_SENDERS, MIN_RECEIVERS, MIN_SENDERS},
    file::file_id::FileId,
    payload::file_sender::{
        FileSenderError,
        FileSenderErrorKind::{self},
    },
    session::session_id::SessionId,
    traits::ByteSerializable,
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Debug, Clone)]
pub struct FileSenderRequest {
    pub session_id: SessionId,
    pub file_id: FileId,
    pub sender_id: u8, // should be set after construction
    pub chunk_size: u16,
    pub senders_length: u8,
    pub senders: Box<[u128]>,
    pub receivers_length: u8,
    pub receivers: Box<[u128]>,
}

impl FileSenderRequest {
    pub fn new(
        session_id: SessionId,
        file_id: FileId,
        chunk_size: u16,
        senders: &[u128],
        receivers: &[u128],
    ) -> Result<FileSenderRequest, FileSenderError> {
        if senders.len() < MIN_SENDERS {
            return Err(FileSenderError {
                kind: FileSenderErrorKind::RequestNotEnoughSenders,
            });
        }
        if senders.len() > MAX_SENDERS {
            return Err(FileSenderError {
                kind: FileSenderErrorKind::RequestTooManySenders,
            });
        }

        if receivers.len() < MIN_RECEIVERS {
            return Err(FileSenderError {
                kind: FileSenderErrorKind::RequestNotEnoughReceivers,
            });
        }
        if receivers.len() > MAX_RECEIVERS {
            return Err(FileSenderError {
                kind: FileSenderErrorKind::RequestTooManyReceivers,
            });
        }

        Ok(FileSenderRequest {
            session_id,
            file_id,
            chunk_size,
            senders_length: senders.len() as u8,
            senders: senders.into(),
            receivers_length: receivers.len() as u8,
            receivers: receivers.into(),
            sender_id: 0,
        })
    }
}

impl ByteSerializable<FileSenderRequest, FileSenderError> for FileSenderRequest {
    fn size_in_bytes(&self) -> usize {
        size_of::<SessionId>()
            + size_of::<FileId>()
            + size_of::<u8>()
            + size_of::<u16>()
            + size_of::<u8>()
            + (self.senders_length as usize * size_of::<u128>())
            + size_of::<u8>()
            + (self.receivers_length as usize * size_of::<u128>())
    }

    fn to_bytes_buffer(&self, buffer: &mut [u8]) -> Result<(), FileSenderError> {
        if buffer.len() != self.size_in_bytes() {
            return Err(FileSenderError {
                kind: FileSenderErrorKind::RequestSerializationBufferWrongLength,
            });
        }

        let mut idx = 0;

        for byte in self.session_id {
            buffer[idx] = byte;
            idx += 1;
        }

        for byte in self.file_id {
            buffer[idx] = byte;
            idx += 1;
        }

        buffer[idx] = self.sender_id;
        idx += 1;

        for byte in self.chunk_size.to_le_bytes() {
            buffer[idx] = byte;
            idx += 1;
        }

        buffer[idx] = self.senders_length;
        idx += 1;

        for sender in &self.senders {
            for byte in sender.to_le_bytes() {
                buffer[idx] = byte;
                idx += 1;
            }
        }

        buffer[idx] = self.receivers_length;
        idx += 1;

        for receiver in &self.receivers {
            for byte in receiver.to_le_bytes() {
                buffer[idx] = byte;
                idx += 1;
            }
        }

        Ok(())
    }

    fn from_bytes(buffer: &[u8]) -> Result<FileSenderRequest, FileSenderError> {
        let mut idx = 0;

        let mut session_id: SessionId = [0u8; size_of::<SessionId>()];
        let Some(session_id_bytes) = buffer.get(idx..idx + size_of::<SessionId>()) else {
            return Err(FileSenderError {
                kind: FileSenderErrorKind::RequestDeserializationSessionIdMisformed,
            });
        };
        for (i, byte) in session_id_bytes.iter().enumerate() {
            session_id[i] = *byte;
        }
        idx += size_of::<SessionId>();

        let mut file_id: FileId = [0u8; size_of::<FileId>()];
        let Some(file_id_bytes) = buffer.get(idx..idx + size_of::<FileId>()) else {
            return Err(FileSenderError {
                kind: FileSenderErrorKind::RequestDeserializationFileIdMisformed,
            });
        };
        for (i, byte) in file_id_bytes.iter().enumerate() {
            file_id[i] = *byte;
        }
        idx += size_of::<FileId>();

        let Some(&sender_id) = buffer.get(idx) else {
            return Err(FileSenderError {
                kind: FileSenderErrorKind::RequestDeserializationSenderIndexMisformed,
            });
        };
        idx += size_of::<u8>();

        let Some(chunk_size_bytes_ref) = buffer.get(idx..idx + size_of::<u16>()) else {
            return Err(FileSenderError {
                kind: FileSenderErrorKind::RequestDeserializationChunkSizeMisformed,
            });
        };
        let chunk_size_bytes: [u8; 2] = [chunk_size_bytes_ref[0], chunk_size_bytes_ref[1]];
        let chunk_size = u16::from_le_bytes(chunk_size_bytes);
        idx += size_of::<u16>();

        let Some(&senders_length) = buffer.get(idx) else {
            return Err(FileSenderError {
                kind: FileSenderErrorKind::RequestDeserializationSendersLengthMisformed,
            });
        };
        idx += size_of::<u8>();

        let mut senders: Vec<u128> = vec![];
        for _ in 0..senders_length {
            let Some(sender_bytes_ref) = buffer.get(idx..idx + size_of::<u128>()) else {
                return Err(FileSenderError {
                    kind: FileSenderErrorKind::RequestDeserializationSendersMisformed,
                });
            };
            let mut sender_bytes = [0u8; 16];
            for (i, byte) in sender_bytes_ref.iter().enumerate() {
                sender_bytes[i] = *byte;
            }
            senders.push(u128::from_le_bytes(sender_bytes));
            idx += size_of::<u128>();
        }

        let Some(&receivers_length) = buffer.get(idx) else {
            return Err(FileSenderError {
                kind: FileSenderErrorKind::RequestDeserializationReceiversLengthMisformed,
            });
        };
        idx += size_of::<u8>();

        let mut receivers: Vec<u128> = vec![];
        for _ in 0..receivers_length {
            let Some(receiver_bytes_ref) = buffer.get(idx..idx + size_of::<u128>()) else {
                return Err(FileSenderError {
                    kind: FileSenderErrorKind::RequestDeserializationReceiversMisformed,
                });
            };
            let mut receiver_bytes = [0u8; 16];
            for (i, byte) in receiver_bytes_ref.iter().enumerate() {
                receiver_bytes[i] = *byte;
            }
            receivers.push(u128::from_le_bytes(receiver_bytes));
            idx += size_of::<u128>();
        }

        Ok(FileSenderRequest {
            session_id,
            file_id,
            sender_id,
            chunk_size,
            senders_length,
            senders: senders.into_boxed_slice(),
            receivers_length: receivers_length,
            receivers: receivers.into_boxed_slice(),
        })
    }
}

#[cfg(test)]
mod tests {
    use core::net::Ipv4Addr;

    use alloc::vec::Vec;

    use crate::{
        file::file_id::{FileId, build_file_id},
        payload::file_sender::FileSenderRequest,
        session::session_id::{SessionId, build_session_id},
        traits::ByteSerializable,
    };

    #[test]
    fn test_file_sender_request_new_ok() {
        let timestamp = 123456789u64;
        let file_name = "MyFileName.txt";
        let file_data = "My file's data is this text.";
        let file_id = build_file_id(file_name, file_data.as_bytes());
        let chunk_size = 1024u16;
        let session_id = build_session_id(file_id, chunk_size, timestamp);
        let senders = [Ipv4Addr::new(192, 181, 1, 100).to_ipv6_mapped().to_bits()];
        let receivers = [
            Ipv4Addr::new(192, 181, 1, 125).to_ipv6_mapped().to_bits(),
            Ipv4Addr::new(192, 181, 1, 175).to_ipv6_mapped().to_bits(),
        ];

        let request =
            FileSenderRequest::new(session_id, file_id, chunk_size, &senders, &receivers).unwrap();
        assert_eq!(request.session_id, session_id);
        assert_eq!(request.file_id, file_id);
        assert_eq!(request.chunk_size, chunk_size);
        assert_eq!(request.senders_length, senders.len() as u8);
        assert_eq!(request.senders[0], senders[0]);
        assert_eq!(request.receivers_length, receivers.len() as u8);
        assert_eq!(request.receivers[0], receivers[0]);
        assert_eq!(request.receivers[1], receivers[1]);
    }

    #[test]
    fn test_file_sender_request_serialized_size_ok() {
        let timestamp = 123456789u64;
        let file_name = "MyFileName.txt";
        let file_data = "My file's data is this text.";
        let file_id = build_file_id(file_name, file_data.as_bytes());
        let chunk_size = 1024u16;
        let session_id = build_session_id(file_id, chunk_size, timestamp);
        let senders = [Ipv4Addr::new(192, 181, 1, 100).to_ipv6_mapped().to_bits()];
        let receivers = [
            Ipv4Addr::new(192, 181, 1, 125).to_ipv6_mapped().to_bits(),
            Ipv4Addr::new(192, 181, 1, 175).to_ipv6_mapped().to_bits(),
        ];

        let request =
            FileSenderRequest::new(session_id, file_id, chunk_size, &senders, &receivers).unwrap();
        assert_eq!(
            request.size_in_bytes(),
            size_of::<SessionId>()
                + size_of::<FileId>()
                + size_of::<u8>()
                + size_of::<u16>()
                + size_of::<u8>()
                + (senders.len() * size_of::<u128>())
                + size_of::<u8>()
                + (receivers.len() * size_of::<u128>())
        );
    }

    #[test]
    fn test_file_sender_request_serialize_ok() {
        let timestamp = 123456789u64;
        let file_name = "MyFileName.txt";
        let file_data = "My file's data is this text.";
        let file_id = build_file_id(file_name, file_data.as_bytes());
        let chunk_size = 1024u16;
        let session_id = build_session_id(file_id, chunk_size, timestamp);
        let sender_id = 23u8;
        let senders = [Ipv4Addr::new(192, 181, 1, 100).to_ipv6_mapped().to_bits()];
        let receivers = [
            Ipv4Addr::new(192, 181, 1, 125).to_ipv6_mapped().to_bits(),
            Ipv4Addr::new(192, 181, 1, 175).to_ipv6_mapped().to_bits(),
        ];

        let mut request =
            FileSenderRequest::new(session_id, file_id, chunk_size, &senders, &receivers).unwrap();
        request.sender_id = sender_id;

        let mut buffer = vec![0u8; request.size_in_bytes()];
        request.to_bytes_buffer(&mut buffer).unwrap();
        let mut idx = 0;

        assert_eq!(buffer[idx..idx + size_of::<SessionId>()], session_id);
        idx += size_of::<SessionId>();

        assert_eq!(buffer[idx..idx + size_of::<FileId>()], file_id);
        idx += size_of::<FileId>();

        assert_eq!(buffer[idx], sender_id);
        idx += size_of::<u8>();

        let mut chunk_size_bytes = [0u8; size_of::<u16>()];
        chunk_size_bytes[0] = buffer[idx];
        idx += size_of::<u8>();
        chunk_size_bytes[1] = buffer[idx];
        idx += size_of::<u8>();
        assert_eq!(u16::from_le_bytes(chunk_size_bytes), chunk_size);

        assert_eq!(buffer[idx], senders.len() as u8);
        idx += 1;

        for actual_sender in senders {
            let mut sender_bytes = [0u8; size_of::<u128>()];
            for i in 0..sender_bytes.len() {
                sender_bytes[i] = buffer[idx + i];
            }
            assert_eq!(u128::from_le_bytes(sender_bytes), actual_sender);
            idx += size_of::<u128>();
        }

        assert_eq!(buffer[idx], receivers.len() as u8);
        idx += 1;

        for actual_receiver in receivers {
            let mut receiver_bytes = [0u8; size_of::<u128>()];
            for i in 0..receiver_bytes.len() {
                receiver_bytes[i] = buffer[idx + i];
            }
            assert_eq!(u128::from_le_bytes(receiver_bytes), actual_receiver);
            idx += size_of::<u128>();
        }
    }

    #[test]
    fn test_file_sender_request_deserialize_ok() {
        let timestamp = 123456789u64;
        let file_name = "MyFileName.txt";
        let file_data = "My file's data is this text.";
        let file_id = build_file_id(file_name, file_data.as_bytes());
        let sender_id = 15u8;
        let chunk_size = 1024u16;
        let session_id = build_session_id(file_id, chunk_size, timestamp);
        let senders = [Ipv4Addr::new(192, 181, 1, 100).to_ipv6_mapped().to_bits()];
        let receivers = [
            Ipv4Addr::new(192, 181, 1, 125).to_ipv6_mapped().to_bits(),
            Ipv4Addr::new(192, 181, 1, 175).to_ipv6_mapped().to_bits(),
        ];

        let mut buffer: Vec<u8> = vec![];
        for byte in session_id {
            buffer.push(byte);
        }
        for byte in file_id {
            buffer.push(byte);
        }
        buffer.push(sender_id);
        for byte in chunk_size.to_le_bytes() {
            buffer.push(byte);
        }
        buffer.push(senders.len() as u8);
        for sender in senders {
            for byte in sender.to_le_bytes() {
                buffer.push(byte);
            }
        }
        buffer.push(receivers.len() as u8);
        for receiver in receivers {
            for byte in receiver.to_le_bytes() {
                buffer.push(byte);
            }
        }

        let deserialized = FileSenderRequest::from_bytes(&buffer).unwrap();

        assert_eq!(deserialized.session_id, session_id);
        assert_eq!(deserialized.file_id, file_id);
        assert_eq!(deserialized.sender_id, sender_id);
        assert_eq!(deserialized.chunk_size, chunk_size);

        assert_eq!(deserialized.senders_length, senders.len() as u8);
        for i in 0..senders.len() {
            assert_eq!(deserialized.senders[i], senders[i]);
        }

        assert_eq!(deserialized.receivers_length, receivers.len() as u8);
        for i in 0..receivers.len() {
            assert_eq!(deserialized.receivers[i], receivers[i]);
        }
    }

    #[test]
    fn test_file_sender_request_serialize_and_deserialize_ok() {
        let timestamp = 123456789u64;
        let file_name = "MyFileName.txt";
        let file_data = "My file's data is this text.";
        let file_id = build_file_id(file_name, file_data.as_bytes());
        let chunk_size = 1024u16;
        let session_id = build_session_id(file_id, chunk_size, timestamp);
        let senders = [Ipv4Addr::new(192, 181, 1, 100).to_ipv6_mapped().to_bits()];
        let receivers = [
            Ipv4Addr::new(192, 181, 1, 125).to_ipv6_mapped().to_bits(),
            Ipv4Addr::new(192, 181, 1, 175).to_ipv6_mapped().to_bits(),
        ];

        let mut request =
            FileSenderRequest::new(session_id, file_id, chunk_size, &senders, &receivers).unwrap();
        request.sender_id = 29;

        let mut buffer = vec![0u8; request.size_in_bytes()];
        request.to_bytes_buffer(&mut buffer).unwrap();

        let deserialized = FileSenderRequest::from_bytes(&buffer).unwrap();

        assert_eq!(request.session_id, deserialized.session_id);
        assert_eq!(request.file_id, deserialized.file_id);
        assert_eq!(request.sender_id, deserialized.sender_id);
        assert_eq!(request.chunk_size, deserialized.chunk_size);
        assert_eq!(request.senders_length, deserialized.senders_length);
        assert_eq!(request.senders[0], deserialized.senders[0]);
        assert_eq!(request.receivers_length, deserialized.receivers_length);
        assert_eq!(request.receivers[0], deserialized.receivers[0]);
        assert_eq!(request.receivers[1], deserialized.receivers[1]);
    }
}
