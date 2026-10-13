use alloc::{boxed::Box, string::String};

pub enum FileType {
    Any,
}

pub struct FileQueryRequest{
    file_name_length: u8,
    file_name: Box<[char]>,
    file_type: FileType,
}
