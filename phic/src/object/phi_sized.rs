use crate::compiler::compiler::PhiCompiler;
use crate::error::phi_error::PhiError;

pub trait PhiSized{
    fn size(&self,compiler:&PhiCompiler) -> Result<u32,PhiError>;
}