#[derive(Clone,Copy,Debug,PartialEq)]
pub enum PhiCVMError {
    InvalidAlloc,
    InvalidInstruction,
    InvalidIdentifier,
    Overflow,
    Underflow,
}
