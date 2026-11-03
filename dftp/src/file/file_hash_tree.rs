// how to represent a tree in code?
// levels as arrays
// i.e. root is an array of 1 node
//   [0] [1] [2] [3] [4] [5] [6] [7] [8] [9]
//     [01]    [23]    [45]    [67]    [89]
//        [0123]          [4567]       [8989]
//              [01234567]    2         [89898989]
//                  [0123456789898989]

// an array of 256-bit (8-byte) hashes
pub type FileHashTree = [[u8; 32]];
