use phic_ir::{cranelift_jit::JITModule, indexmap::IndexMap, vm::{func::{phic_func::PhiCIRFunc, phic_parameter::PhiCIRParameter, phic_property_decl::PhiCIRPropertyDecl}, object::phic_interface::{PhiCIRInterfaceFunc}, phic_thread::PhiCThreadContext, types::phic_type::PhiCIRType}};
use phic_ir::vm::object::phic_impl::PhiCIRImpl;
use phic_ir::vm::phic_vm::PhiCVM;
use crate::{ast::{phic_block::PhiCBlock}, phic_error::PhiCError};

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCVMNode {
    pub name: String,
    pub members: Vec<PhiCMember>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum PhiCMember {
    Function(String, IndexMap<String, PhiCIRParameter>, PhiCIRType, PhiCBlock),
    Class(String, IndexMap<String, PhiCIRParameter>,Vec<PhiCClassMember>),
    Interface(String, IndexMap<String, PhiCIRInterfaceFunc>),
}
#[derive(Clone, Debug, PartialEq)]
pub enum PhiCClassMember{
    Function(String, IndexMap<String, PhiCIRParameter>, PhiCIRType, PhiCBlock),
    ExplicitProperty(String,PhiCIRType,PhiCBlock,PhiCBlock)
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
                    vm.declare_function(jit,name.clone(),parameters.clone(),vec![return_type.clone()],segment,PhiCThreadContext::Global).map_err(|e|PhiCError::VM(e))?;
                }
                PhiCMember::Class(name,properties,implementations) => {
                    let mut functions = IndexMap::new();
                    let mut explicit_properties = IndexMap::new();
                    for member in implementations.iter() {
                        match member {
                            PhiCClassMember::Function(name, parameters, return_type, block) => {
                                let segment = block.compile().map_err(|e|PhiCError::AST(e))?;
                                functions.insert(name.clone(),PhiCIRFunc::new(name.clone(),parameters.clone(),vec![return_type.clone()],segment));
                            }
                            PhiCClassMember::ExplicitProperty(name,return_type,getter,setter) => {
                                explicit_properties.insert(name.clone(),PhiCIRPropertyDecl::new(name.clone(),return_type.clone(),getter.compile().map_err(|e|PhiCError::AST(e))?,setter.compile().map_err(|e|PhiCError::AST(e))?));
                            }
                        }
                    }
                    
                    vm.declare_class(jit, name.clone(), properties.clone(), PhiCIRImpl::new(functions,explicit_properties)).map_err(|e|PhiCError::VM(e))?;
                }
                PhiCMember::Interface(name,properties) => {
                    vm.declare_interface(jit, name.clone(), properties.clone()).map_err(|e|PhiCError::VM(e))?;
                }
            }
        }
        Ok(())
    }
}