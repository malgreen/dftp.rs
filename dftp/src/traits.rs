pub trait ByteSerializable<T, E> {
    fn size_in_bytes(&self) -> usize;
    fn to_bytes_buffer(&self, buffer: &mut [u8]) -> Result<(), E>;
    fn from_bytes(buffer: &[u8]) -> Result<T, E>;
}
