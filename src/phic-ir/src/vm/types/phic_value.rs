use cranelift::prelude::Value;
use crate::vm::types::phic_type_decl::PhiCIRType;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCIRValue<'a>{
    pub type_decl: PhiCIRType<'a>,
    pub value: Value
}
impl <'a> PhiCIRValue<'a> {
    pub fn new(type_decl: PhiCIRType<'a>, value: Value) -> PhiCIRValue<'a>{
        PhiCIRValue {
            type_decl,
            value
        }
    }
}