use std::{
    net::UdpSocket,
    time::{SystemTime, UNIX_EPOCH},
};

use dftp::{
    file::file_type::FileType,
    header::Header,
    packet::Packet,
    payload::{Payload, file_query::FileQueryRequest},
    traits::ByteSerializable,
};

use crate::error::DgetError;

pub struct Query {
    // waiting_to_send: bool,
    // waiting_for_response: bool,
    // waiting_to_respond: bool,
    // request: FileQueryRequest,
    // response: Optional<FileQueryResponse>,
}

impl Query {
    pub fn send_file_query_request(
        ip: String,
        file_name: String,
        file_type: FileType,
    ) -> Result<(), DgetError> {
        // TODO: very simple example for now
        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
        let request = FileQueryRequest::new(timestamp, file_type, &file_name)?;

        let mut payload_buffer = vec![0u8; request.serialized_size()];
        request.serialize(&mut payload_buffer)?;
        let payload = Payload::FileQueryRequest(request);

        let header = Header::for_payload(&payload, &payload_buffer);

        let packet = Packet { header, payload };
        let mut packet_buffer = vec![0u8; packet.serialized_size()];
        packet.serialize(&mut packet_buffer)?;

        let socket = UdpSocket::bind("0.0.0.0:0")?;

        socket.send_to(&packet_buffer, ip + ":34254")?;

        Ok(())
    }
}
