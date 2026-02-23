#[derive(Clone,Copy,Debug,PartialEq)]
pub enum PhiCVMError {
    AllocError,
    InvalidIdentifier,
    TypeError,
    Underflow,
}
