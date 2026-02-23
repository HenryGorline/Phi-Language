use cranelift::prelude::Value;
use crate::types::phic_type_def::PhiCTypeDef;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCValue<'a>{
    pub type_decl: PhiCTypeDef<'a>,
    pub value: Value
}
impl <'a>PhiCValue<'a> {
    pub fn new(type_decl: PhiCTypeDef<'a>, value: Value) -> PhiCValue<'a> {
        PhiCValue {
            type_decl,
            value
        }
    }
}