use cranelift_jit::JITModule;
use indexmap::IndexMap;

use crate::vm::{
    object::phic_impl::PhiCImpl, phic_vm::PhiCVM, phic_vm_error::PhiCVMError,
    types::phic_type::PhiCIRType,
};

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCIRClass<'a> {
    pub name: &'a str,
    pub properties: IndexMap<&'a str, PhiCIRType<'a>>,
    pub implementation: PhiCImpl<'a>,
}
impl<'a> PhiCIRClass<'a> {
    pub fn new(
        name: &'a str,
        properties: IndexMap<&'a str, PhiCIRType<'a>>,
        implementation: PhiCImpl<'a>,
    ) -> Self {
        PhiCIRClass {
            name,
            properties,
            implementation,
        }
    }
    pub fn size(&self, module: &PhiCVM) -> Result<u32, PhiCVMError> {
        let mut size = 0;
        for property in &self.properties {
            size += property.1.layout().size(module)?;
        }
        Ok(size)
    }
    pub fn setup(&self, jit: &mut JITModule, vm: &mut PhiCVM<'a>) -> Result<(), PhiCVMError> {
        self.implementation.setup(self, vm, jit)?;
        Ok(())
    }
    pub fn offset(
        &self,
        vm: &PhiCVM<'a>,
        property_name: &'a str,
    ) -> Result<(PhiCIRType<'a>, u32), PhiCVMError> {
        let mut offset = 0;
        for property in &self.properties {
            if *property.0 == property_name {
                return Ok((property.1.clone(), offset));
            }
            offset += property.1.layout().size(vm)?;
        }
        Err(PhiCVMError::InvalidIdentifier(
            format!("Property '{}' not found in class '{}'", property_name, self.name),
        ))
    }
}
