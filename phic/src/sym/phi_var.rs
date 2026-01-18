use cranelift::codegen::ir::StackSlot;

use crate::types::phi_type::PhiType;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiVar{
    pub type_decl: PhiType,
    pub slot: StackSlot,
    pub initialized: bool
}
impl  PhiVar{
    pub fn new(type_decl: PhiType, slot: StackSlot, initialized: bool)->PhiVar{
        PhiVar{
            type_decl,
            slot,
            initialized
        }   
    }
}