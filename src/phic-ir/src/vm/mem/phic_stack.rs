use crate::vm::phic_vm_error::PhiCVMError;
use crate::vm::types::phic_value::PhiCIRValue;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCStack<'a> {
    pub values: Vec<PhiCIRValue<'a>>,
}
impl <'a>PhiCStack<'a>{
    pub fn new() -> PhiCStack<'a> {
        PhiCStack { values: Vec::new() }
    }
    pub fn push(&mut self, value: PhiCIRValue<'a>){
        self.values.push(value);
    }
    pub fn pop(&mut self) -> Result<PhiCIRValue<'a>,PhiCVMError<'a>> {
        self.values.pop().ok_or(PhiCVMError::Underflow)
    }
    pub fn peek(&mut self) -> Result<PhiCIRValue<'a>,PhiCVMError<'a>> {
        self.values.last().cloned().ok_or(PhiCVMError::Underflow)
    }
    pub fn clear(&mut self) {
        self.values.clear();
    }
}