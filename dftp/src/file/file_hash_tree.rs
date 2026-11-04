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

// an array of 256-bit (8-byte) hashes
pub type FileHash = [u8; 32];
pub type FileHashTree = [FileHash];

pub fn build_file_hash_tree(file_chunks: &[&[u8]]) -> Box<FileHashTree> {
    todo!()
    // let mut file_hash_tree: Vec<FileHash> = vec![];
    // // build leaf nodes
    // for &chunk in file_chunks {
    //     file_hash_tree.push(Sha256::digest(chunk).into());
    // }
    // let leaf_amount = file_hash_tree.len();
    // let height = leaf_amount.ilog2() + 1 + 1; // because ilog rounds down
    // let f = (leaf_amount as f128).log2().ceil() as i64;

    // let i = 0;
    // while i < leaf_amount {}
    // for mut i in 0..leaf_amount {}

    // file_hash_tree.into()
}

// fn build_tree_recursive(nodes: &mut Vec<FileHash>) -> {
//     if nodes.len()
// }
