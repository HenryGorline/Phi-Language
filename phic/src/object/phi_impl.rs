use cranelift_object::ObjectModule;
use crate::compiler::compiler::PhiCompiler;
use crate::object::phi_object::generic_name_mangle;
use crate::sym::phi_parameter::PhiParameter;
use crate::error::phi_error::PhiError;
use crate::func::phi_func::PhiFunc;
use crate::types::phi_type::PhiType;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiImpl {
    pub functions: Vec<PhiFunc>,
}
impl PhiImpl {
    pub fn new(functions: Vec<PhiFunc>) -> PhiImpl {
        PhiImpl { functions }
    }
    pub fn setup(&self, compiler: &mut PhiCompiler,traits: Vec<String>, module: &mut ObjectModule,name: String,generics: Vec<PhiType>) -> Result<(), PhiError> {
        let mangled_name = generic_name_mangle(name.clone(),generics.clone());
        for trait_ in traits.iter() {
            let trait_ = compiler.get_trait(trait_.clone())?;
            for function in trait_.implementation.functions.iter() {
                let mut new_parameters: Vec<PhiParameter> = vec![PhiParameter::new(
                    String::from("this"),
                    PhiType::Custom(name.clone(),generics.clone()),
                    None,
                )];
                new_parameters.extend(function.parameters.clone());
                compiler.declare_function(module,PhiFunc::new(
                    format!("{}_{}", mangled_name, function.name),
                    new_parameters,
                    function.return_type.clone(),
                    function.block.clone(),
                ))?;
            }
        }
        for function in self.functions.iter() {
            let mut function = function.clone();
            let mut new_parameters = vec![PhiParameter::new(
                String::from("this"),
                PhiType::Custom(name.clone(),generics.clone()),
                None,
            )];
            new_parameters.extend(function.parameters.clone());

            let function_name = format!("{}_{}", mangled_name, function.name);
            function.name = function_name.clone();
            compiler.declare_function(module,PhiFunc::new(
                function_name,
                new_parameters,
                function.return_type.clone(),
                function.block.clone(),
            ))?;
        }
        Ok(())
    }
}
