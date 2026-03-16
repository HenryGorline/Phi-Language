use cranelift::codegen::ir::FuncRef;
use indexmap::IndexMap;
use crate::vm::{func::phic_parameter::PhiCIRParameter, types::phic_type::PhiCIRType};

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCIRFuncCall{
    pub func_ref:FuncRef,
    pub params:IndexMap<String,PhiCIRParameter>,
    pub return_types:Vec<PhiCIRType>,
}
impl PhiCIRFuncCall{
    pub fn new(func_ref:FuncRef,params:IndexMap<String,PhiCIRParameter>,return_types:Vec<PhiCIRType>) -> Self {
        PhiCIRFuncCall{func_ref,params,return_types}
    }
}