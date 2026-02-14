use crate::compiler::phi_compiler::PhiCompiler;
use crate::error::phi_error::{PhiError, PhiErrorType};
use crate::object::phi_impl::PhiImpl;
use crate::sym::phi_parameter::PhiParameter;
use crate::types::phi_type::PhiType;

#[derive(Clone, Debug)]
pub struct PhiEnum {
    pub name: String,
    pub variants: Vec<PhiParameter>,
    pub implementation: PhiImpl,
}
impl PhiEnum {
    pub fn new(name: String, variants: Vec<PhiParameter>, implementation: PhiImpl) -> PhiEnum {
        PhiEnum {
            name,
            variants,
            implementation,
        }
    }
    pub fn size(&self, compiler: &PhiCompiler) -> Result<u32, PhiError> {
        let mut size = 0;
        for variant in &self.variants {
            let variant_size = variant.type_.size(compiler)?;
            if size < variant_size {
                size = variant_size;
            }
        }
        Ok(size)
    }
    pub fn variant(&self, name: &str) -> Result<(PhiParameter,usize), PhiError> {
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