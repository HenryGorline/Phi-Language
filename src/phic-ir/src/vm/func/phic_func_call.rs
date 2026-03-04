use cranelift::codegen::ir::FuncRef;
use indexmap::IndexMap;
use crate::vm::types::phic_type::PhiCIRType;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCIRFuncCall<'a>{
    pub func_ref:FuncRef,
    pub params:IndexMap<&'a str,PhiCIRType<'a>>,
    pub return_types:Vec<PhiCIRType<'a>>,
}
impl <'a>PhiCIRFuncCall<'a> {
    pub fn new(func_ref:FuncRef,params:IndexMap<&'a str,PhiCIRType<'a>>,return_types:Vec<PhiCIRType<'a>>) -> Self {
        PhiCIRFuncCall{func_ref,params,return_types}
    }
}