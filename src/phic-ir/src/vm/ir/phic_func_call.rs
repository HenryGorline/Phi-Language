use cranelift::codegen::ir::FuncRef;
use crate::vm::types::phic_type_decl::PhiCIRType;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCIRFuncCall{
    pub func_ref:FuncRef,
    pub return_types:Vec<PhiCIRType>,
}
impl PhiCIRFuncCall {
    pub fn new(func_ref:FuncRef,return_types:Vec<PhiCIRType>) -> Self {
        PhiCIRFuncCall{func_ref,return_types}
    }
}