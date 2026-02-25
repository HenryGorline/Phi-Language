use cranelift::prelude::Value;
use crate::vm::types::phic_type_decl::PhiCIRType;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCIRValue{
    pub type_decl: PhiCIRType,
    pub value: Value
}
impl PhiCIRValue {
    pub fn new(type_decl: PhiCIRType, value: Value) -> PhiCIRValue{
        PhiCIRValue {
            type_decl,
            value
        }
    }
}