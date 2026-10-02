use sha2::{Digest, Sha256};

/// Files are identified by a 32-byte hash of the file name and content
type FileId = [u8; 32];

// TODO: error handling
pub fn build_file_id(file_name: &str, file_content: &str) -> Result<FileId, std::io::Error> {
    let mut hasher = Sha256::new();

    hasher.update(file_name);
    hasher.update(file_content);

    Ok(hasher.finalize().into())
}

#[cfg(test)]
mod tests {
    use hex_literal::hex;

    use super::*;

    #[test]
    fn build_file_id_works() {
        let file_name = "my_file.txt";
        let file_content = "this is my file's content.
there are many like it, but this one is mine.";

        let file_id = build_file_id(file_name, file_content).unwrap();
        std::println!("{:x?}", file_id);

        // TODO: I would rather use std::from_utf8(file_id)
        //          but that doesn't work, for some reason
        assert_eq!(
            file_id,
            hex!("37be52d863ad3b41668e56be5b18f15ffd3fd1d7a58a15e6022f18e2bed4cf69")
        );
    }
}
