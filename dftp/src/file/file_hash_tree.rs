// how to represent a tree in code?
// levels as arrays
// i.e. root is an array of 1 node
//   [0] [1] [2] [3] [4] [5] [6] [7] [8] [9]
//     [01]    [23]    [45]    [67]    [89]
//        [0123]          [4567]       [8989]
//              [01234567]    2         [89898989]
//                  [0123456789898989]

use alloc::{boxed::Box, vec::Vec};
use sha2::{Digest, Sha256};

/// A 256-bit (8-byte) hash
pub type H256 = [u8; 32];

pub type FileHashTree = [H256];

pub fn build_file_hash_tree(
    file_chunks: &[Box<[u8]>],
) -> Result<Box<FileHashTree>, FileHashTreeError> {
    if file_chunks.len() == 0 {
        return Err(FileHashTreeError {
            kind: FileHashTreeErrorKind::NoChunks,
        });
    }

    let mut file_hash_tree: Vec<H256> = vec![];

    // build leaf nodes
    for chunk in file_chunks {
        file_hash_tree.push(Sha256::digest(chunk).into());
    }
    let leaf_amount = file_hash_tree.len();

    if file_hash_tree.len() > 1 {
        build_tree_recursive(&mut file_hash_tree, 0, leaf_amount);
    }

    Ok(file_hash_tree.into())
}

fn build_tree_recursive(tree: &mut Vec<H256>, mut start: usize, end: usize) {
    let mut counter = 0;
    while start < end {
        let left = &tree[start];
        let right = if start + 1 < end {
            &tree[start + 1]
        } else {
            left
        };
        start += 2;
        let mut hasher = Sha256::new();
        hasher.update(left);
        hasher.update(right);
        let parent: H256 = hasher.finalize().into();
        tree.push(parent);
        counter += 1;
    }
    if counter == 1 {
        return;
    } else {
        build_tree_recursive(tree, end, end + counter);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum FileHashTreeErrorKind {
    NoChunks,
    TooManyChunks,
}

#[derive(Debug)]
pub struct FileHashTreeError {
    pub kind: FileHashTreeErrorKind,
}

#[cfg(test)]
mod tests {
    use crate::file::{file_chunk::build_file_chunks, file_hash_tree::build_file_hash_tree};

    #[test]
    fn build_file_hash_tree_ok() {
        let file_data = "Hello world! This is my file data.";
        let chunk_size = 8u16;
        let chunks = build_file_chunks(file_data.as_bytes(), chunk_size);
        let file_hash_tree = build_file_hash_tree(&chunks).unwrap();
        assert_eq!(file_hash_tree.len(), 11);
    }

    #[test]
    fn build_file_hash_tree_ok_one_chunk() {
        let file_data = "Hello world! This is my file data.";
        let chunk_size = file_data.len() as u16;
        let chunks = build_file_chunks(file_data.as_bytes(), chunk_size);
        let file_hash_tree = build_file_hash_tree(&chunks).unwrap();
        assert_eq!(file_hash_tree.len(), 1);
    }
}
