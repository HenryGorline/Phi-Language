use cranelift_jit::JITModule;
use crate::{compiler::phi_compiler::PhiCompiler, error::phi_error::{PhiError, PhiErrorType}, sym::phi_parameter::PhiParameter};
use crate::object::phi_class_impl::PhiClassImpl;

#[derive(Clone,Debug)]
pub struct PhiClass{
    pub name: String,
    pub properties: Vec<PhiParameter>,
    pub implementation: PhiClassImpl
}
impl PhiClass {
    pub fn new(name: String, properties: Vec<PhiParameter>, implementation: PhiClassImpl) -> Self {
        PhiClass { name, properties, implementation }
    }
    pub fn setup(&self, compiler: &mut PhiCompiler, module: &mut JITModule) -> Result<(), PhiError> {
        self.implementation.setup(compiler, module, self.clone())
    }
    pub fn size(&self, compiler: &PhiCompiler) -> Result<u32, PhiError> {
        let mut size = 0;
        for property in &self.properties {
            size += property.type_.size(compiler)?;
        }
        Ok(size)
    }
    pub fn offset(&self, compiler: &PhiCompiler, property_name: &str) -> Result<(PhiParameter,u32), PhiError> {
        let mut offset = 0;
        for property in &self.properties {
            if property.name == property_name {
                return Ok((property.clone(), offset));
            }
            offset += property.type_.size(compiler)?;
        }
        Err(PhiError::new(
            format!("Property '{}' not found in class '{}'", property_name, self.name),
            PhiErrorType::InvalidIdentifier,
        ))
    }
}