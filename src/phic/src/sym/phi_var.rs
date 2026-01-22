use cranelift::codegen::ir::StackSlot;

use crate::types::phi_type::PhiType;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiVar{
    pub type_decl: PhiType,
    pub slot: StackSlot,
    pub mutable: bool,
    pub initialized: bool
}
impl  PhiVar{
    pub fn new(type_decl: PhiType, slot: StackSlot, mutable: bool, initialized: bool)->PhiVar{
        PhiVar{
            type_decl,
            slot,
            mutable,
            initialized
        }   
    }
}