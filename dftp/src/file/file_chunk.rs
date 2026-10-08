use alloc::vec::Vec;

// TODO: u64 vs usize

pub fn get_chunk_amount(file_size_bytes: u64, chunk_size_bytes: u64) -> u64 {
    (chunk_size_bytes * file_size_bytes.div_ceil(chunk_size_bytes)) / chunk_size_bytes
}

pub fn build_file_chunks(
    file_content: &[u8],
    chunk_size_bytes: u64,
) -> Vec<Vec<u8>> {
    let mut chunks: Vec<Vec<u8>> = vec![];
    let chunk_amount = get_chunk_amount(file_content.len() as u64, chunk_size_bytes);
    for c in 0..chunk_amount as u64 {
        let mut chunk: Vec<u8> = vec![0; chunk_size_bytes as usize];
        let start = (c * chunk_size_bytes) as usize;
        let end= start + chunk_size_bytes as usize;
        for (i, j) in (start..end).enumerate()  {
            if j >= file_content.len() {
                break;
            }
            chunk[i] = file_content[j];
        }
        chunks.push(chunk);
    }

    chunks
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn get_chunk_amount_works() {
        // hex: 5468697320697320736f6d652066696c6520636f6e74656e742e2049742069732061626f757420746f206265206368756e6b65642e
        let file_content = "This is some file content. It is about to be chunked.";
        let expected_chunk_amount = 27;
        let actual_chunk_amount = get_chunk_amount(file_content.bytes().len() as u64, 2);

        assert_eq!(actual_chunk_amount, expected_chunk_amount);
    }

    #[test]
    fn build_file_chunks_works() {
        let file_content = "This is some file content. It is about to be chunked.";
        let chunks = build_file_chunks(file_content.as_bytes(), 32);
        assert_eq!(chunks, vec![b""]);
    }
}
