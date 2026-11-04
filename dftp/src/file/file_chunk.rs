use alloc::{boxed::Box, vec::Vec};

// TODO: u64 vs usize

pub fn get_chunk_amount(file_size_bytes: u64, chunk_size_bytes: u16) -> u64 {
    (chunk_size_bytes as u64 * file_size_bytes.div_ceil(chunk_size_bytes as u64))
        / chunk_size_bytes as u64
}

// TODO: vec vs arrays
pub fn build_file_chunks(file_content: &[u8], chunk_size_bytes: u16) -> Box<[Box<[u8]>]> {
    let mut chunks: Vec<Box<[u8]>> = vec![];
    let chunk_amount = get_chunk_amount(file_content.len() as u64, chunk_size_bytes);
    for c in 0..chunk_amount as u64 {
        let mut chunk: Vec<u8> = vec![0; chunk_size_bytes as usize];
        let start = (c * chunk_size_bytes as u64) as usize;
        let end = start + chunk_size_bytes as usize;
        for (i, j) in (start..end).enumerate() {
            if j >= file_content.len() {
                break;
            }
            chunk[i] = file_content[j];
        }
        chunks.push(chunk.into_boxed_slice());
    }

    chunks.into_boxed_slice()
}

#[cfg(test)]
mod tests {
    use super::*;
    use const_hex as hex;

    #[test]
    fn get_chunk_amount_ok() {
        // hex: 5468697320697320736f6d652066696c6520636f6e74656e742e2049742069732061626f757420746f206265206368756e6b65642e
        let file_content = "This is some file content. It is about to be chunked.";
        let expected_chunk_amount = 27;
        let actual_chunk_amount = get_chunk_amount(file_content.bytes().len() as u64, 2);

        assert_eq!(actual_chunk_amount, expected_chunk_amount);
    }

    #[test]
    fn build_file_chunks_ok() {
        let file_content = "This is some file content.";

        // sanity check
        assert_eq!(
            hex::encode(file_content),
            "5468697320697320736f6d652066696c6520636f6e74656e742e"
        );

        let expected_chunks = vec![
            hex::decode("5468697320697320736f6d652066696c")
                .unwrap()
                .into_boxed_slice(),
            hex::decode("6520636f6e74656e742e000000000000")
                .unwrap()
                .into_boxed_slice(),
        ]
        .into_boxed_slice();
        let actual_chunks = build_file_chunks(file_content.as_bytes(), 16);

        assert_eq!(expected_chunks, actual_chunks);
    }
}
