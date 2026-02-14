use cranelift_jit::JITModule;

use crate::compiler::phi_compiler::PhiCompiler;
use crate::error::phi_error::{PhiError, PhiErrorType};
use crate::object::phi_impl::PhiImpl;
use crate::types::phi_type::PhiType;

#[derive(Clone, Debug)]
pub struct PhiEnum {
    pub name: String,
    pub variants: Vec<PhiEnumVariant>,
    pub implementation: PhiImpl,
}
impl PhiEnum {
    pub fn new(name: String, variants: Vec<PhiEnumVariant>, implementation: PhiImpl) -> PhiEnum {
        PhiEnum {
            name,
            variants,
            implementation,
        }
    }
    pub fn setup(&self, compiler: &mut PhiCompiler, module: &mut JITModule) -> Result<(), PhiError> {
        self.implementation.setup(compiler, module, self.name.clone())
    }
    pub fn size(&self, compiler: &PhiCompiler) -> Result<u32, PhiError> {
        let mut size = 0;
        for variant in &self.variants {
            let variant_size = variant.size(compiler)?;
            if size < variant_size {
                size = variant_size;
            }
        }
        Ok(size)
    }
    pub fn variant(&self, name: &str) -> Result<(PhiEnumVariant,usize), PhiError> {
        for (index, variant) in self.variants.iter().enumerate() {
            if variant.name == name {
                return Ok((variant.clone(),index));
            }
        }
        Err(PhiError::new(
            format!("Variant '{}' not found in enum '{}'", name, self.name),
            PhiErrorType::InvalidIdentifier,
        ))
    }
}
#[derive(Clone, Debug)]
pub struct PhiEnumVariant {
    pub name: String,
    pub parameters: Vec<PhiType>,
}
impl PhiEnumVariant {
    pub fn new(name: String, parameters: Vec<PhiType>) -> PhiEnumVariant {
        PhiEnumVariant { name, parameters }
    }
    pub fn size(&self, compiler: &PhiCompiler) -> Result<u32, PhiError> {
        let mut size = 0;
        for param in &self.parameters {
            size += param.size(compiler)?;
        }
        Ok(size)
    }
}