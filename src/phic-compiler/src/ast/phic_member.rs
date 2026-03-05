use phic_ir::{cranelift_jit::JITModule, indexmap::IndexMap, vm::{func::phic_func::PhiCIRFunc, types::phic_type::PhiCIRType}};
use phic_ir::vm::object::phic_class::PhiCIRClass;
use phic_ir::vm::phic_vm::PhiCVM;
use crate::{ast::{phic_block::PhiCBlock}, phic_error::PhiCError};

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCVMNode<'a> {
    pub name: &'a str,
    pub members: Vec<PhiCMember<'a>>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum PhiCMember<'a> {
    Function(&'a str, IndexMap<&'a str, PhiCIRType<'a>>, PhiCIRType<'a>, PhiCBlock<'a>),
    Record(&'a str, IndexMap<&'a str, PhiCIRType<'a>>,IndexMap<&'a str, (IndexMap<&'a str, PhiCIRType<'a>>, PhiCIRType<'a>,PhiCBlock<'a>)>),
    Class(&'a str, IndexMap<&'a str, (IndexMap<&'a str, PhiCIRType<'a>>, PhiCIRType<'a>,PhiCBlock<'a>)>),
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
                PhiCMember::Function(name, parameters, return_type, block) => {
                    let segment = block.compile().map_err(|e|PhiCError::AST(e))?;
                    vm.declare_function(jit,name,parameters.clone(),vec![return_type.clone()],segment).map_err(|e|PhiCError::VM(e))?;
                }
                PhiCMember::Record(name,properties,implementations) => {
                    let mut functions = IndexMap::new();
                    for (name, (parameters, return_type, block)) in implementations.iter() {
                        let segment = block.compile().map_err(|e|PhiCError::AST(e))?;
                        functions.insert(*name,PhiCIRFunc::new(name,parameters.clone(),vec![return_type.clone()],segment));
                    }
                    vm.declare_record(jit, name, properties.clone(), PhiCIRClass::new(functions)).map_err(|e|PhiCError::VM(e))?;
                }
                PhiCMember::Class(name,implementations) => {
                    let mut functions = IndexMap::new();
                    for (name, (parameters, return_type, block)) in implementations.iter() {
                        let segment = block.compile().map_err(|e|PhiCError::AST(e))?;
                        functions.insert(*name,PhiCIRFunc::new(name,parameters.clone(),vec![return_type.clone()],segment));
                    }
                    vm.declare_record(jit, name, properties.clone(), PhiCIRClass::new(functions)).map_err(|e|PhiCError::VM(e))?;
                }
            }
        }
        Ok(())
    }
}