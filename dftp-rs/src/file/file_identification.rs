use std::{fs::File, io::Read, path::Path};
use sha2::{Sha256, Digest};


/// Files are identified by a 32-byte hash of the file name and content
type FileId = [u8; 32];

// TODO: error handling
pub fn build_file_id(file_name: &str, file_content: &str) -> Result<FileId, std::io::Error> {
    let mut hasher = Sha256::new();
    
    hasher.update(file_name);
    // hasher.update(file_content);

    Ok(hasher.finalize().into())
}



#[cfg(test)]
mod tests {
    use log::{info, warn};

use super::*;
    

    #[test]
    fn build_file_id_works() {
        let file_name = "my_file.txt";
        let file_content = "
            this is my file content!
            it is a very small file...
        ";
        let f = build_file_id(file_name, file_content).unwrap();
        // let v = Vec::from(f);
        // let s = String::from_utf8(v).unwrap();
        std::println!("{:x?}", f);
        // std::println!(String::);
        
    }
}
