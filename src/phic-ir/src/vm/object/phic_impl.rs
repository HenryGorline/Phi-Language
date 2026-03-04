use cranelift_jit::JITModule;
use indexmap::IndexMap;

use crate::vm::{func::phic_func::PhiCIRFunc, object::phic_class::PhiCIRClass, phic_vm::PhiCVM, phic_vm_error::PhiCVMError, types::phic_type::PhiCIRType};

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCImpl<'a> {
    pub functions: IndexMap<&'a str,PhiCIRFunc<'a>>
}
impl <'a> PhiCImpl<'a> {
    pub fn new(functions: IndexMap<&'a str,PhiCIRFunc<'a>>) -> Self {
        PhiCImpl{functions}
    }
    pub fn setup(&mut self, class:&PhiCIRClass<'a>,module:&mut PhiCVM<'a>,jit:&mut JITModule) -> Result<(),PhiCVMError> {
        for (name,func) in &self.functions {
            let mut func = func.clone();
            let mut new_params = IndexMap::new();
            new_params.insert(class.name,PhiCIRType::Class(class.name));
            new_params.extend(func.parameters.iter().map(|(name,type_)|(*name,type_.clone())));
            func.parameters = new_params;
            module.declare_function(jit,name,func.parameters,func.return_types,func.segment)?;
        }
        Ok(())
    }
}