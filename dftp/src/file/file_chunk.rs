fn get_chunk_amount(file_size_bytes: u64, chunk_size_bytes: u64) -> u64 {
    (chunk_size_bytes * file_size_bytes.div_ceil(chunk_size_bytes)) / chunk_size_bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_chunk_amount_works() {
        let file_content = "This is some file content. It is about to be chunked.";
        let expected_chunk_amount = 27;
        let actual_chunk_amount = get_chunk_amount(file_content.bytes().len() as u64, 2);

        assert_eq!(actual_chunk_amount, expected_chunk_amount);
    }
}
