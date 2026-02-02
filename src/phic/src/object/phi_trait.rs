use cranelift_jit::JITModule;

use crate::compiler::phi_compiler::PhiCompiler;
use crate::error::phi_error::{PhiError, PhiErrorType};
use crate::object::phi_impl::PhiImpl;
use crate::types::phi_type::PhiType;
use crate::types::phi_type_parameter::{PhiTypeParameter, pass_generic, setup_generics};

#[derive(Clone, Debug, PartialEq)]
pub struct PhiTrait {
    pub name: String,
    pub type_parameters: Vec<PhiTypeParameter>,
    pub implementation: PhiImpl
}
impl PhiTrait {
    pub fn new(name: String, type_parameters: Vec<PhiTypeParameter>,implementation: PhiImpl) -> Self {
        Self { name,type_parameters, implementation }
    }
    pub fn is_(&self,compiler:&PhiCompiler,type_:PhiType,implementation:&mut PhiImpl)->Result<(),PhiError>{
        match type_.clone(){
            PhiType::Custom(name,_) => {
                let class = compiler.get_class(name.clone())?;
                for impl_ in self.implementation.functions.clone(){
                    if impl_.block.statements.len() == 0{
                        if !class.has_function(impl_.name.clone()).is_ok() {
                            return Err(PhiError::new(
                                format!("Type '{}' does not implement function '{}' of trait '{}'", type_.to_string(), impl_.name.clone(), self.name),
                                PhiErrorType::InvalidOperation,
                            ))
                        } else {
                            let func = class.get_function(impl_.name.clone());
                            if func.parameters != impl_.parameters{
                                return Err(PhiError::new(
                                    format!("Type '{}' does not implement function '{}' of trait '{}' with correct parameters", type_.to_string(), impl_.name.clone(), self.name),
                                    PhiErrorType::InvalidDeclaration,
                                ))
                            }
                            if func.return_type != impl_.return_type{
                                return Err(PhiError::new(
                                    format!("Type '{}' does not implement function '{}' of trait '{}' with correct return type", type_.to_string(), impl_.name.clone(), self.name),
                                    PhiErrorType::InvalidDeclaration,
                                ))
                            }
                            
                        }
                    } else {
                        implementation.functions.push(impl_.clone());
                    }
                }
                Ok(())

            },
            _ =>{
                Err(PhiError::new(
                    format!("Type {} does not implement trait {}", type_.to_string(), self.name),
                    PhiErrorType::InvalidOperation,
                ))
            }
        }
    }
    pub fn pass_generics(
        &self,
        compiler: &mut PhiCompiler,
        jit: &mut JITModule,
        type_args: Vec<PhiType>,
    ) -> Result<PhiTrait, PhiError> {
        if type_args.len() == 0 {
            return Ok(self.clone());
        }
        let generics = setup_generics(compiler, jit,self.type_parameters.clone(), type_args.clone())?;
        let mut trait_ = self.clone();
        trait_.name = format!(
            "{}<{}>",
            self.name,
            type_args
                .iter()
                .map(|x| x.to_string())
                .collect::<Vec<String>>()
                .join(",")
        );
        for function in trait_.implementation.functions.iter_mut() {
            for statement in function.block.statements.iter_mut() {
                statement.pass_generics(compiler, jit, generics.clone());
            }
            for parameter in function.parameters.iter_mut() {
                pass_generic(&mut parameter.type_, generics.clone());
            }
            pass_generic(&mut function.return_type, generics.clone());
        }
        compiler.modules.last_mut().unwrap().traits.insert(trait_.name.clone(), trait_.clone());
        Ok(trait_)
    }
}