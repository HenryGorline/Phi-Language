use cranelift::prelude::Value;
use crate::types::phic_type::PhiCType;

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct PhiCValue{
    pub type_decl: PhiCType,
    pub value: Value
}
impl PhiCValue {
    pub fn new(type_decl: PhiCType, value: Value) -> PhiCValue {
        PhiCValue {
            type_decl,
            value
        }
    }
}