use cranelift::codegen::ir::FuncRef;

use crate::types::phic_type::PhiCType;

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct PhiCIRFuncCall<'a>{
    pub func_ref:FuncRef,
    pub return_types:&'a [PhiCType],
}
impl <'a> PhiCIRFuncCall<'a> {
    pub fn new(func_ref:FuncRef,return_types:&'a [PhiCType]) -> Self {
        PhiCIRFuncCall{func_ref,return_types}
    }
}