#[derive(Clone,Debug,PartialEq)]
pub enum PhiCVMError{
    AllocError,
    InvalidIdentifier,
    InvalidState(String),
    TypeError,
    Underflow,
}
