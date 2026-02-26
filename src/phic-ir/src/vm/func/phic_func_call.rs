use cranelift::codegen::ir::FuncRef;
use crate::vm::types::phic_type_decl::PhiCIRType;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCIRFuncCall<'a>{
    pub func_ref:FuncRef,
    pub return_types:Vec<PhiCIRType<'a>>,
}
impl <'a>PhiCIRFuncCall<'a> {
    pub fn new(func_ref:FuncRef,return_types:Vec<PhiCIRType<'a>>) -> Self {
        PhiCIRFuncCall{func_ref,return_types}
    }
}