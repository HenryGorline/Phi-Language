#[derive(Clone,Copy,Debug,PartialEq)]
pub enum PhiCVMError {
    InvalidAlloc,
    InvalidIdentifier,
    Overflow,
    Underflow,
}
