#[derive(Clone,Debug,PartialEq)]
pub enum PhiCVMError{
    AllocError,
    InvalidIdentifier(String),
    InvalidState(String),
    TypeError(String),
    Underflow,
    RuntimeError(String),
}
