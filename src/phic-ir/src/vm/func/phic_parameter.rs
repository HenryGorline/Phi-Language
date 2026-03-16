use crate::vm::types::phic_type::PhiCIRType;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCIRParameter{
    pub type_decl: PhiCIRType,
    pub mutable: bool
}
impl PhiCIRParameter {
    pub fn new(type_decl: PhiCIRType, mutable: bool) -> Self {
        PhiCIRParameter { type_decl, mutable }
    }
}