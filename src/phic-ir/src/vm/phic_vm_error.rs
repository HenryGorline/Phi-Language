#[derive(Clone,Copy,Debug,PartialEq)]
pub enum PhiCVMError<'a> {
    AllocError,
    InvalidIdentifier,
    InvalidState(&'a str),
    TypeError,
    Underflow,
}
