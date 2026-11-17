use cranelift::prelude::Value;
use crate::core::value::phic_type::PhiCType;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCValue<'a>{
    pub value: Value,
    pub type_decl : PhiCType<'a>,
}
impl <'a> PhiCValue<'a>{
    pub fn new(value: Value,type_decl:PhiCType) -> PhiCValue{
        PhiCValue{
            value,
            type_decl,
        }
    }
}