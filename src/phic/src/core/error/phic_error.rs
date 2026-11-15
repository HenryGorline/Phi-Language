#[derive(Clone,Debug,PartialEq)]
pub struct PhiCError{
    pub error_type: PhiCErrorType,
    pub message: String,
}
impl PhiCError{
    pub fn new(error_type: PhiCErrorType,message: String) -> PhiCError{
        PhiCError{
            error_type,
            message
        }
    }
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum PhiCErrorType{
    ParsingError,
    UnknownIdentifier,
    InvalidIdentifier,
    InvalidValue,
    InvalidAssignment,
    OutOfMemory,
}