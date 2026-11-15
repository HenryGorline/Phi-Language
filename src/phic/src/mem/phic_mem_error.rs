#[derive(Clone,Debug)]
pub enum PhiCMemError{
    OutOfMemory,
    InvalidLayout,
    InvalidHandle,
    UnknownPtr
}