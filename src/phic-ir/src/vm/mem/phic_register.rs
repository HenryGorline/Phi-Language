use crate::{types::phic_value::PhiCValue, vm::phic_vm_error::PhiCVMError};

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCRegister {
    pub values: Vec<PhiCValue>,
}
impl PhiCRegister{
    pub fn new() -> PhiCRegister {
        PhiCRegister { values: Vec::new() }
    }
    pub fn push(&mut self, value: PhiCValue){
        self.values.push(value);
    }
    pub fn pop(&mut self) -> Result<PhiCValue,PhiCVMError> {
        self.values.pop().ok_or(PhiCVMError::Underflow)
    }
    pub fn peek(&mut self) -> Result<PhiCValue,PhiCVMError> {
        self.values.last().cloned().ok_or(PhiCVMError::Underflow)
    }
    pub fn clear(&mut self) {
        self.values.clear();
    }
}