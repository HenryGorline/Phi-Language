use cranelift::codegen::ir::FuncRef;

use crate::types::phic_type_def::PhiCTypeDef;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCIRFuncCall{
    pub func_ref:FuncRef,
    pub return_types:Vec<PhiCTypeDef>,
}
impl PhiCIRFuncCall {
    pub fn new(func_ref:FuncRef,return_types:Vec<PhiCTypeDef>) -> Self {
        PhiCIRFuncCall{func_ref,return_types}
    }
}