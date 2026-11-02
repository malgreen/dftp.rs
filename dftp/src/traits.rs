pub trait ByteSerializable<T, E> {
    fn serialized_size(&self) -> usize;
    fn serialize(&self, buffer: &mut [u8]) -> Result<(), E>;
    fn deserialize(buffer: &[u8]) -> Result<T, E>;
}
