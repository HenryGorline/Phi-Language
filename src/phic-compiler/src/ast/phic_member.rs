use phic_ir::{cranelift_jit::JITModule, indexmap::IndexMap, vm::{func::phic_func::PhiCIRFunc, types::phic_type::PhiCIRType}};
use phic_ir::vm::object::phic_class::PhiCIRClass;
use phic_ir::vm::phic_vm::PhiCVM;
use crate::{ast::{phic_block::PhiCBlock}, phic_error::PhiCError};

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCVMNode {
    pub name: String,
    pub members: Vec<PhiCMember>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum PhiCMember {
    Function(String, IndexMap<String, PhiCIRType>, PhiCIRType, PhiCBlock),
    Record(String, IndexMap<String, PhiCIRType>,IndexMap<String, (IndexMap<String, PhiCIRType>, PhiCIRType,PhiCBlock)>),
    Class(String, IndexMap<String, (IndexMap<String, PhiCIRType>, PhiCIRType,PhiCBlock)>),
}
impl PhiCVMNode {
    pub fn new(name: String,members: Vec<PhiCMember>) -> Self {
        Self {
            name,
            members
        }
    }
    pub fn compile(&self, jit:&mut JITModule, vm:&mut PhiCVM) -> Result<(), PhiCError> {
        vm.declare_module(self.name.clone());
        for member in &self.members {
            match member {
                PhiCMember::Function(name, parameters, return_type, block) => {
                    let segment = block.compile().map_err(|e|PhiCError::AST(e))?;
                    vm.declare_function(jit,name.clone(),parameters.clone(),vec![return_type.clone()],segment).map_err(|e|PhiCError::VM(e))?;
                }
                PhiCMember::Record(name,properties,implementations) => {
                    let mut functions = IndexMap::new();
                    for (name, (parameters, return_type, block)) in implementations.iter() {
                        let segment = block.compile().map_err(|e|PhiCError::AST(e))?;
                        functions.insert(name.clone(),PhiCIRFunc::new(name.clone(),parameters.clone(),vec![return_type.clone()],segment));
                    }
                    vm.declare_record(jit, name.clone(), properties.clone(), PhiCIRClass::new(functions)).map_err(|e|PhiCError::VM(e))?;
                }
                PhiCMember::Class(name,implementations) => {
                    let mut functions = IndexMap::new();
                    for (name, (parameters, return_type, block)) in implementations.iter() {
                        let segment = block.compile().map_err(|e|PhiCError::AST(e))?;
                        functions.insert(name.clone(),PhiCIRFunc::new(name.clone(),parameters.clone(),vec![return_type.clone()],segment));
                    }
                    vm.declare_class(name.clone(), PhiCIRClass::new(functions)).map_err(|e|PhiCError::VM(e))?;
                }
            }
        }
        Ok(())
    }
}