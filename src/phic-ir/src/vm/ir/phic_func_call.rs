use cranelift::codegen::ir::FuncRef;
use crate::types::phic_type_decl::PhiCTypeDecl;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCIRFuncCall{
    pub func_ref:FuncRef,
    pub return_types:Vec<PhiCTypeDecl>,
}
impl PhiCIRFuncCall {
    pub fn new(func_ref:FuncRef,return_types:Vec<PhiCTypeDecl>) -> Self {
        PhiCIRFuncCall{func_ref,return_types}
    }
}