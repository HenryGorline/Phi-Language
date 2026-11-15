use cranelift::codegen::ir::StackSlot;
use crate::core::value::phic_type::PhiCType;

#[derive(Clone,Debug)]
pub struct PhiCVar{
    pub type_decl: PhiCType,
    pub slot: StackSlot,
    pub var_type: PhiCVarType
}
#[derive(Clone,Debug,PartialEq)]
pub enum PhiCVarType{
    Var(bool),
    Const
}
impl PhiCVar{
    pub fn new(type_decl: PhiCType, slot: StackSlot, var_type: PhiCVarType)->PhiCVar{
        PhiCVar{
            type_decl,
            slot,
            var_type
        }
    }
}