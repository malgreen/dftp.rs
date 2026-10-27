use sha2::{Digest, Sha256};

/// Files are identified by a 32-byte hash of the file name and content
pub type FileId = [u8; 32];

// TODO: error handling
pub fn build_file_id(file_name: &str, file_content: &[u8]) -> FileId {
    let mut hasher = Sha256::new();

    hasher.update(file_name);
    hasher.update(file_content);

    hasher.finalize().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    use const_hex as hex; // TODO: maybe unnecessary. try to remove dependency.
    #[test]
    fn build_file_id_works_with_text() {
        // hex: 6d795f66696c652e747874
        let file_name = "my_file.txt";

        // hex: 74686973206973206d792066696c65277320636f6e74656e742e20746865726520617265206d616e79206c696b652069742c206275742074686973206f6e65206973206d696e652e
        let file_content = "\
        this is my file's content. \
        there are many like it, but this one is mine.";

        let file_id = build_file_id(&file_name, &file_content.as_bytes());

        assert_eq!(
            hex::encode(file_id),
            "228cb2c823a0e3c55d4291c2b148b9535f81937ba9a54b5290ddd53154434bef"
        );
    }

    #[test]
    fn build_file_id_works_with_bytes() {
        // hex: 6d795f646174612e62696e
        let file_name = "my_data.bin";

        // hex: 4d78d8afe26dd15d0c7122dba509698710bea9bedfecbee6e654f0a44d371387d14f1403882f6ab2c7f8f89383de8d2b4b699ec6970305c885d27cd8b6678bc1
        let file_content = hex::decode(
            // these are just random bytes
            "4d 78 d8 af e2 6d d1 5d 0c 71 22 db a5 09 69 87\
             10 be a9 be df ec be e6 e6 54 f0 a4 4d 37 13 87\
             d1 4f 14 03 88 2f 6a b2 c7 f8 f8 93 83 de 8d 2b\
             4b 69 9e c6 97 03 05 c8 85 d2 7c d8 b6 67 8b c1"
                .replace([' ', '\n'], ""),
        )
        .unwrap();

        let file_id = build_file_id(file_name, file_content.as_slice());
        assert_eq!(
            hex::encode(file_id),
            "1c2fdab0e18742862a5394c1632f5ce5447561ed0338dce022cc74cbfa299ddd"
        );
    }
}
