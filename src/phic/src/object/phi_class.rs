use cranelift_jit::JITModule;

use crate::{compiler::phi_compiler::PhiCompiler, error::phi_error::PhiError, object::phi_impl::PhiImpl, sym::phi_parameter::PhiParameter};
#[derive(Clone,Debug,PartialEq)]
pub struct PhiClass{
    pub name: String,
    pub properties: Vec<PhiParameter>,
    pub implementation: PhiImpl
}
impl PhiClass {
    pub fn new(name: String, properties: Vec<PhiParameter>, implementation: PhiImpl) -> Self {
        PhiClass { name, properties, implementation }
    }
    pub fn setup(&self, compiler: &mut PhiCompiler, module: &mut JITModule) -> Result<(), PhiError> {
        self.implementation.setup(compiler, module, self.clone())
    }
}