#[derive(Clone,Debug,PartialEq)]
pub struct PhiError{
    pub message: String,
    pub error_type: PhiErrorType
}
impl PhiError{
    pub fn new(message: String, error_type: PhiErrorType) -> PhiError{
        PhiError{
            message,
            error_type
        }
    }
}
#[derive(Clone,Debug,PartialEq)]
pub enum PhiErrorType{
    ParsingError,
    LinkerError,
    InvalidIdentifier,
    InvalidDeclaration,
    InvalidAssignment,
    InvalidArgument,
    InvalidReturn,
    InvalidOperation,
    InvalidProgram,
    OutOfHeapMemory,
}