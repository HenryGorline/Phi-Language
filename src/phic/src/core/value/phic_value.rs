use cranelift::prelude::Value;
use crate::core::value::phic_type::PhiCType;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCValue{
    pub value: Value,
    pub type_decl : PhiCType,
}
impl  PhiCValue{
    pub fn new(value: Value,type_decl:PhiCType) -> PhiCValue{
        PhiCValue{
            value,
            type_decl,
        }
    }
}