use cranelift_jit::JITModule;
use indexmap::IndexMap;

use crate::vm::object::phic_access::PhiCAccess;
use crate::vm::{
    phic_vm::PhiCVM, phic_vm_error::PhiCVMError,
    types::phic_type::PhiCIRType,
};
use crate::vm::object::phic_class::PhiCIRClass;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCIRStruct {
    pub name: String,
    pub properties: IndexMap<String, (PhiCAccess, PhiCIRType)>,
    pub class: PhiCIRClass,
}
impl PhiCIRStruct {
    pub fn new(
        name: String,
        properties: IndexMap<String, (PhiCAccess, PhiCIRType)>,
        class: PhiCIRClass,
    ) -> Self {
        PhiCIRStruct {
            name,
            properties,
            class,
        }
    }
    pub fn size(&self, module: &PhiCVM) -> Result<u32, PhiCVMError> {
        let mut size = 0;
        for property in &self.properties {
            size += property.1.1.layout().size(module)?;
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
                return Ok((property.1.1.clone(), offset));
            }
            offset += property.1.1.layout().size(vm)?;
        }
        Err(PhiCVMError::InvalidIdentifier(
            format!("Property '{}' not found in class '{}'", property_name, self.name),
        ))
    }
}
