#[derive(Debug)]
pub enum MemoryError{
    OutOfMemory,
    SizeMismatch,
    InvalidHandle,
    UnknownPtr
}