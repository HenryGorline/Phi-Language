use cranelift::prelude::Value;
use crate::types::phi_type::PhiType;
#[derive(Clone,Debug,PartialEq)]
pub struct PhiValue{
    pub value: Value,
    pub type_decl : PhiType,
}
impl  PhiValue{
    pub fn new(value: Value,type_decl:PhiType) -> PhiValue{
        PhiValue{
            value,
            type_decl,
        }
    }
}