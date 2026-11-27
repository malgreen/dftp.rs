use alloc::{boxed::Box, vec::Vec};
use sha2::{Digest, Sha256};

/// A 256-bit (8-byte) hash
pub type H256 = [u8; 32];
pub type FileHashTree = [H256];

pub fn build_file_hash_tree(
    file_chunks: &[Box<[u8]>],
    max_height: usize,
) -> Result<Box<FileHashTree>, FileHashTreeError> {
    if file_chunks.len() == 0 {
        return Err(FileHashTreeError {
            kind: FileHashTreeErrorKind::NoChunks,
        });
    }

    if max_height <= 1 {
        return Err(FileHashTreeError {
            kind: FileHashTreeErrorKind::MaxHeightMustBeMoreThan1,
        });
    }

    let mut file_hash_tree: Vec<H256> = vec![];

    // build leaf nodes
    for chunk in file_chunks {
        file_hash_tree.push(Sha256::digest(chunk).into());
    }
    // pad leaves with zero blocks until it is a multiple of 2 (binary)
    while (file_hash_tree.len() as f64).log2().fract() != 0.0 {
        file_hash_tree.push([0u8; 32]);
    }

    if file_hash_tree.len() > 1 {
        let leaf_amount = file_hash_tree.len();
        build_tree_recursive(&mut file_hash_tree, 0, leaf_amount);
    }
    // formula: H = ceil(log2(node_count + 1))
    let tree_height = (file_hash_tree.len() as f64 + 1.0).log2().ceil() as usize;
    if tree_height > max_height {
        // cut off the bottom tree_height - max_height levels
        let levels_to_remove = tree_height - max_height;
        for _ in 0..levels_to_remove {
            // find left-most node (i.e. start)
            let mut start = 0;
            loop {
                let left = start * 2 + 1;
                if file_hash_tree.get(left) == None {
                    break;
                }
                start = left;
            }

            file_hash_tree.drain(start..);
        }
    }

    Ok(file_hash_tree.into())
}

fn build_tree_recursive(tree: &mut Vec<H256>, mut start: usize, end: usize) {
    let mut counter = 0;
    while start < end {
        let left = tree[start + counter].clone();
        let right = match tree.get(start + counter + 1) {
            Some(_) if start + counter + 1 >= end + counter => left.clone(),
            Some(r) => r.clone(),
            None => left.clone(),
        };
        let mut hasher = Sha256::new();
        hasher.update(left);
        hasher.update(right);
        let parent: H256 = hasher.finalize().into();
        let i_parent = match start {
            _ if start > 0 => start / 2,
            _ => 0,
        };
        tree.insert(i_parent, parent);
        counter += 1;
        start += 2;
    }
    if counter == 1 {
        return;
    } else {
        build_tree_recursive(tree, 0, counter);
    }
}

/// Returns the chunk indices of chunks that fail to build correct branches in the tree.
/// Filters out indices of padded chunks.
pub fn compare_file_hash_trees(
    tree_a: &FileHashTree,
    tree_b: &FileHashTree,
    chunk_count: usize,
) -> Result<Box<[usize]>, FileHashTreeError> {
    if tree_a.len() != tree_b.len() {
        return Err(FileHashTreeError {
            kind: FileHashTreeErrorKind::TreeComparisonForDifferentSizedTrees,
        });
    }

    // get incorrect leaf nodes without taking into account
    // whether or not the three has been cut off
    let mut incorrect_leaf_indices = vec![];
    compare_hash_trees_recursive(tree_a, tree_b, 0, &mut incorrect_leaf_indices);

    let mut padded_chunk_count = chunk_count;
    while (padded_chunk_count as f64).log2().fract() != 0.0 {
        padded_chunk_count += 1
    }
    let padded_tree_size = padded_chunk_count * 2 - 1;

    let leaf_count = tree_a.len() + 1 / 2;
    incorrect_leaf_indices = if leaf_count == padded_chunk_count {
        // i.e. if the tree is not cut off
        incorrect_leaf_indices.into()
    } else {
        // i.e. if the tree has been cut off
        let mut incorrect_chunk_indices: Vec<usize> = vec![];
        for node in incorrect_leaf_indices {
            incorrect_chunk_indices.append(&mut find_all_leaves_connected_to_node(
                node,
                padded_tree_size,
            ));
        }
        incorrect_chunk_indices.into()
    };

    // map array indices to chunk indices. formula:
    //     i_leaf = chunk_count + i_node - node_count
    Ok(incorrect_leaf_indices
        .iter()
        .map(|i| i + padded_chunk_count - padded_tree_size)
        .filter(|&i| i < chunk_count) // don't return padded chunks
        .collect())
}

fn find_all_leaves_connected_to_node(node_index: usize, tree_size: usize) -> Vec<usize> {
    // just find the left-most connected leaf and the right-most connected leaf
    // all of the leaves between these two are then connected to the node
    let mut leftmost_chunk = node_index;
    while leftmost_chunk * 2 + 1 < tree_size {
        leftmost_chunk = leftmost_chunk * 2 + 1
    }
    let mut rightmost_chunk = node_index;
    while rightmost_chunk * 2 + 2 < tree_size {
        rightmost_chunk = rightmost_chunk * 2 + 2
    }

    (leftmost_chunk..=rightmost_chunk).collect()
}

fn compare_hash_trees_recursive(
    a: &FileHashTree,
    b: &FileHashTree,
    i: usize,
    incorrect_leaf_nodes: &mut Vec<usize>,
) {
    let i_left = i * 2 + 1;
    let i_right = i * 2 + 2;
    if a[i] != b[i] {
        if a.get(i_left) != None {
            compare_hash_trees_recursive(a, b, i_left, incorrect_leaf_nodes);
        }
        if a.get(i_right) != None {
            compare_hash_trees_recursive(a, b, i_right, incorrect_leaf_nodes);
        }
        if a.get(i_left) == None && a.get(i_right) == None {
            // i.e. leaf node
            incorrect_leaf_nodes.push(i);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum FileHashTreeErrorKind {
    NoChunks,
    TooManyChunks,
    TreeComparisonForDifferentSizedTrees,
    MaxHeightMustBeMoreThan1,
}

#[derive(Debug)]
pub struct FileHashTreeError {
    pub kind: FileHashTreeErrorKind,
}

#[cfg(test)]
mod tests {
    use alloc::boxed::Box;

    use crate::{
        constants::MAX_FILE_HASH_TREE_HEIGHT,
        file::{
            file_chunk::build_file_chunks,
            file_hash_tree::{build_file_hash_tree, compare_file_hash_trees},
        },
    };

    #[test]
    fn build_file_hash_tree_ok_not_a_power_of_2() {
        let file_data = "Hello world! This is my file data."; // length: 34
        let chunk_size = 8u16;
        let chunks = build_file_chunks(file_data.as_bytes(), chunk_size);
        let file_hash_tree = build_file_hash_tree(&chunks, MAX_FILE_HASH_TREE_HEIGHT).unwrap();
        assert_eq!(file_hash_tree.len(), 15); // because leaves are padded
    }

    #[test]
    fn build_file_hash_tree_ok_one_chunk() {
        let file_data = "Hello world! This is my file data.";
        let chunk_size = file_data.len() as u16;
        let chunks = build_file_chunks(file_data.as_bytes(), chunk_size);
        let file_hash_tree = build_file_hash_tree(&chunks, MAX_FILE_HASH_TREE_HEIGHT).unwrap();
        assert_eq!(file_hash_tree.len(), 1);
    }

    #[test]
    fn build_file_hash_tree_ok_max_height_2() {
        let file_data = "Hello world! This is my file data.";
        let chunk_size = 2u16;
        let chunks = build_file_chunks(file_data.as_bytes(), chunk_size); // 17 chunks
        let file_hash_tree = build_file_hash_tree(&chunks, 3).unwrap(); // padded to 32 leaf nodes
        assert_eq!(file_hash_tree.len(), 7);
    }

    #[test]
    fn compare_file_hash_trees_ok_a_power_of_2() {
        let chunk_size = 2u16;

        let file_data_a = "Hello world!! This is some data."; // lengtH: 32
        let chunks_a = build_file_chunks(file_data_a.as_bytes(), chunk_size);
        let tree_a = build_file_hash_tree(&chunks_a, MAX_FILE_HASH_TREE_HEIGHT).unwrap();

        let file_data_b = "Hello world!! This is ???? data.";
        let chunks_b = build_file_chunks(file_data_b.as_bytes(), chunk_size);
        let tree_b = build_file_hash_tree(&chunks_b, MAX_FILE_HASH_TREE_HEIGHT).unwrap();

        assert_ne!(tree_a, tree_b); // sanity check

        let expected_result: Box<[usize]> = vec![11, 12].into_boxed_slice();
        let actual_result = compare_file_hash_trees(&tree_a, &tree_b, chunks_a.len()).unwrap();
        assert_eq!(actual_result, expected_result);
    }

    #[test]
    fn compare_file_hash_trees_ok_not_a_power_of_2() {
        let chunk_size = 2u16;

        let file_data_a = "Hello world! This is my file data."; // length: 34
        let chunks_a = build_file_chunks(file_data_a.as_bytes(), chunk_size);
        let tree_a = build_file_hash_tree(&chunks_a, MAX_FILE_HASH_TREE_HEIGHT).unwrap();

        let file_data_b = "Hello world! This is my ???? data."; // length: 34
        let chunks_b = build_file_chunks(file_data_b.as_bytes(), chunk_size);
        let tree_b = build_file_hash_tree(&chunks_b, MAX_FILE_HASH_TREE_HEIGHT).unwrap();

        assert_ne!(tree_a, tree_b); // sanity check

        let expected_result: Box<[usize]> = vec![12, 13].into_boxed_slice();
        let actual_result = compare_file_hash_trees(&tree_a, &tree_b, chunks_a.len()).unwrap();
        assert_eq!(actual_result, expected_result);
    }

    #[test]
    fn compare_file_hash_trees_ok_max_height_3_not_a_power_of_2() {
        let chunk_size = 2u16;
        let max_height = 3;
        let file_data_a = "Hello world! This is my file data.";
        let chunks_a = build_file_chunks(file_data_a.as_bytes(), chunk_size); // 17 chunks
        let tree_a = build_file_hash_tree(&chunks_a, max_height).unwrap(); // padded to 32 leaf nodes

        let file_data_b = "Hello ?????! This is my file data?"; // incorrect chunk indices 12 & 13
        let chunks_b = build_file_chunks(file_data_b.as_bytes(), chunk_size); // 17 chunks
        let tree_b = build_file_hash_tree(&chunks_b, max_height).unwrap(); // padded to 32 leaf nodes

        let result = compare_file_hash_trees(&tree_a, &tree_b, chunks_a.len()).unwrap();
        assert_eq!(result, vec![0, 1, 2, 3, 4, 5, 6, 7, 16].into());
    }
}
