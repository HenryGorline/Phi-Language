use crate::vm::phic_vm_error::PhiCVMError;
use crate::vm::types::phic_value::PhiCIRValue;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCStack {
    pub values: Vec<PhiCIRValue>,
}
impl PhiCStack{
    pub fn new() -> PhiCStack {
        PhiCStack { values: Vec::new() }
    }
    pub fn push(&mut self, value: PhiCIRValue){
        self.values.push(value);
    }
    pub fn pop(&mut self) -> Result<PhiCIRValue,PhiCVMError> {
        self.values.pop().ok_or(PhiCVMError::Underflow)
    }
    pub fn peek(&mut self) -> Result<PhiCIRValue,PhiCVMError> {
        self.values.last().cloned().ok_or(PhiCVMError::Underflow)
    }
    pub fn clear(&mut self) {
        self.values.clear();
    }
}