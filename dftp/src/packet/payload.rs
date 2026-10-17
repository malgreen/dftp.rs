pub type Payload = [u8];

#[repr(u8)]
pub enum PayloadKind {
    Ack = 001,
    Nack = 002,
}
