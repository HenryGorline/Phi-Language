use cranelift_jit::JITModule;

use crate::{
    compiler::phi_compiler::PhiCompiler, error::phi_error::PhiError, func::phi_func::PhiFunc,
    object::phi_class::PhiClass, sym::phi_parameter::PhiParameter, types::phi_type::PhiType,
};

#[derive(Clone, Debug, PartialEq)]
pub struct PhiImpl {
    pub func: Vec<PhiFunc>,
}
impl PhiImpl {
    pub fn new(func: Vec<PhiFunc>) -> Self {
        PhiImpl { func }
    }
    pub fn setup(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        class: PhiClass,
    ) -> Result<(), PhiError> {
        for func in &self.func {
            let mut func = func.clone();
            let mut parameters = vec![];
            parameters.push(PhiParameter::new(
                String::from("self"),
                PhiType::Class(class.name.clone()),
                None,
            ));
            parameters.extend(func.parameters.clone());
            func.parameters = parameters;
            func.name = format!("{}.{}", class.name, func.name);
            compiler.declare_function(module, func)?;
        }
        Ok(())
    }
}
