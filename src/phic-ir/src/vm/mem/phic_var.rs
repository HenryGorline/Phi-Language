
use cranelift::codegen::ir::StackSlot;
use crate::vm::types::phic_type::PhiCIRType;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCIRVar{
    pub type_decl: PhiCIRType,
    pub slot: Option<StackSlot>,
    pub mutability: Option<bool>,
}
impl PhiCIRVar {
    pub fn new(type_decl: PhiCIRType, slot: Option<StackSlot>,mutability:Option<bool>) -> PhiCIRVar {
        PhiCIRVar {
            type_decl,
            slot,
            mutability,
        }
    }
}
