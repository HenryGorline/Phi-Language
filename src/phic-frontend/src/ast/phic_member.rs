use phic_ir::{cranelift_jit::JITModule, vm::{phic_vm::PhiCVM}};

use crate::{ast::{phic_func::PhiCFunc}, phic_error::PhiCError};

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCVMNode<'a> {
    pub name: &'a str,
    pub members: Vec<PhiCMember<'a>>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum PhiCMember<'a> {
    Function(PhiCFunc<'a>)
}
impl <'a>PhiCVMNode<'a> {
    pub fn new(name: &'a str,members: Vec<PhiCMember<'a>>) -> Self {
        Self {
            name,
            members
        }
    }
    pub fn compile(&self, jit:&mut JITModule, vm:&mut PhiCVM<'a>) -> Result<(), PhiCError> {
        vm.declare_module(self.name);
        for member in &self.members {
            match member {
                PhiCMember::Function(func) => {
                    let segment = func.block.compile().map_err(|e|PhiCError::AST(e))?;
                    vm.declare_function(jit,func.name,func.parameters.clone(),vec![func.return_type.clone()],segment).map_err(|e|PhiCError::VM(e))?;
                },
            }
        }
        Ok(())
    }
}