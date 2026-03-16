use cranelift_jit::JITModule;
use indexmap::IndexMap;

use crate::vm::func::phic_parameter::PhiCIRParameter;
use crate::vm::object::phic_impl::{PhiCIRImpl};
use crate::vm::{
    phic_vm::PhiCVM, phic_vm_error::PhiCVMError,
    types::phic_type::PhiCIRType,
};

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCIRClass {
    pub name: String,
    pub properties: IndexMap<String,PhiCIRParameter>,
    pub class: PhiCIRImpl,
}
impl PhiCIRClass {
    pub fn new(
        name: String,
        properties: IndexMap<String, PhiCIRParameter>,
        class: PhiCIRImpl,
    ) -> Self {
        PhiCIRClass {
            name,
            properties,
            class,
        }
    }
    pub fn size(&self, module: &PhiCVM) -> Result<u32, PhiCVMError> {
        let mut size = 0;
        for property in &self.properties {
            size += property.1.type_decl.layout().size(module)?;
        }
        Ok(size)
    }
    pub fn setup(&self, jit: &mut JITModule, vm: &mut PhiCVM) -> Result<(), PhiCVMError> {
        self.class.setup(self, vm, jit)?;
        Ok(())
    }
    pub fn offset(
        &self,
        vm: &PhiCVM,
        property_name: String,
    ) -> Result<(PhiCIRType, u32), PhiCVMError> {
        let mut offset = 0;
        for property in &self.properties {
            if *property.0 == property_name {
                return Ok((property.1.type_decl.clone(), offset));
            }
            offset += property.1.type_decl.layout().size(vm)?;
        }
        Err(PhiCVMError::InvalidIdentifier(
            format!("Property '{}' not found in class '{}'", property_name, self.name),
        ))
    }
}
