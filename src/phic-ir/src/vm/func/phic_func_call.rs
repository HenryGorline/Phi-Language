use cranelift::codegen::ir::FuncRef;
use indexmap::IndexMap;
use crate::vm::types::phic_type::PhiCIRType;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCIRFuncCall{
    pub func_ref:FuncRef,
    pub params:IndexMap<String,PhiCIRType>,
    pub return_types:Vec<PhiCIRType>,
}
impl PhiCIRFuncCall{
    pub fn new(func_ref:FuncRef,params:IndexMap<String,PhiCIRType>,return_types:Vec<PhiCIRType>) -> Self {
        PhiCIRFuncCall{func_ref,params,return_types}
    }
}