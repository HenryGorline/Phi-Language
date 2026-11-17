use cranelift::codegen::ir::StackSlot;
use crate::core::value::phic_type::PhiCType;

#[derive(Clone,Debug)]
pub struct PhiCVar<'a>{
    pub type_decl: PhiCType<'a>,
    pub slot: StackSlot,
    pub var_type: PhiCVarType
}
#[derive(Clone,Debug,PartialEq)]
pub enum PhiCVarType{
    Var(bool),
    Const
}
impl <'a>PhiCVar<'a>{
    pub fn new(type_decl: PhiCType<'a>, slot: StackSlot, var_type: PhiCVarType)->PhiCVar<'a>{
        PhiCVar{
            type_decl,
            slot,
            var_type
        }
    }
}