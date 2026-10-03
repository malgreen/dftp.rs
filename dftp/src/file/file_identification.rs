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
    use super::*;
    use core::fmt::Write;

    #[test]
    fn build_file_id_works() {
        let file_name = "my_file.txt";
        let file_content = "this is my file's content.
there are many like it, but this one is mine.";
        let file_id = build_file_id(file_name, file_content).unwrap();

        let mut file_id_buffer = String::new();
        for byte in file_id {
            // write each bytes as hexadecimal. pad with 0 if not two characters.
            assert!(write!(&mut file_id_buffer, "{:02x}", byte).is_ok());
        }

        assert_eq!(
            file_id_buffer,
            "37be52d863ad3b41668e56be5b18f15ffd3fd1d7a58a15e6022f18e2bed4cf69"
        );
    }
}
