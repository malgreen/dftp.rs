use core::fmt::Display;

pub trait ByteSerializable<T, E> {
    fn size_in_bytes(&self) -> usize;
    fn to_bytes_buffer(&self, buffer: &mut [u8]) -> Result<(), E>;
    fn from_bytes(buffer: &[u8]) -> Result<T, E>;
}

impl ByteSerializable<[u8; 32], ByteSerializableError> for [u8; 32] {
    fn size_in_bytes(&self) -> usize {
        size_of_val(self)
    }

    fn to_bytes_buffer(&self, buffer: &mut [u8]) -> Result<(), ByteSerializableError> {
        if buffer.len() != self.len() {
            return Err(ByteSerializableError {
                kind: ByteSerializableErrorKind::SerializationBufferWrongLength,
            });
        }

        for i in 0..self.len() {
            buffer[i] = self[i];
        }

        Ok(())
    }

    fn from_bytes(buffer: &[u8]) -> Result<[u8; 32], ByteSerializableError> {
        let mut session_id = [0u8; 32];
        if buffer.len() != session_id.len() {
            return Err(ByteSerializableError {
                kind: ByteSerializableErrorKind::DeserializationBufferWrongLength,
            });
        }

        for i in 0..buffer.len() {
            session_id[i] = buffer[i];
        }

        Ok(session_id)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ByteSerializableErrorKind {
    SerializationBufferWrongLength,
    DeserializationBufferWrongLength,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByteSerializableError {
    pub kind: ByteSerializableErrorKind,
}

impl Display for ByteSerializableError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "ID error: {:?}", self.kind)
    }
}
