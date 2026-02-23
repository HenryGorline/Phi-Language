use cranelift::prelude::Value;
use crate::types::phic_type_decl::PhiCTypeDecl;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCValue{
    pub type_decl: PhiCTypeDecl,
    pub value: Value
}
impl PhiCValue {
    pub fn new(type_decl: PhiCTypeDecl, value: Value) -> PhiCValue{
        PhiCValue {
            type_decl,
            value
        }
    }
}