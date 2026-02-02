use cranelift_jit::JITModule;
use indexmap::IndexMap;

use crate::compiler::phi_compiler::PhiCompiler;
use crate::error::phi_error::{PhiError, PhiErrorType};
use crate::expr::phi_expr::PhiExpr;
use crate::func::phi_func::{PhiFunc, PhiFuncType};
use crate::object::phi_impl::PhiImpl;
use crate::object::phi_sized::PhiSized;
use crate::stmt::phi_block::PhiBlock;
use crate::stmt::phi_stmt::PhiStmt;
use crate::sym::phi_parameter::PhiParameter;
use crate::types::phi_type::PhiType;
use crate::types::phi_type_parameter::{PhiTypeParameter, pass_generic, setup_generics};

#[derive(Clone, Debug, PartialEq)]
pub struct PhiClass {
    pub name: String,

    pub type_parameters: Vec<PhiTypeParameter>,

    pub parameters: Vec<PhiClassParameter>,

    pub traits: Vec<(String,Vec<PhiType>)>,
    pub implementation: PhiImpl,
}
#[derive(Clone, Debug, PartialEq)]
pub struct PhiClassParameter {
    pub parameter: PhiParameter,
    pub with: Option<WithClause>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum WithClause {
    Select(Vec<String>),
    All,
}
impl PhiClassParameter {
    pub fn new(parameter: PhiParameter, with: Option<WithClause>) -> PhiClassParameter {
        PhiClassParameter { parameter, with }
    }
}
impl PhiClass {
    pub fn new(
        name: String,
        type_parameters: Vec<PhiTypeParameter>,
        parameters: Vec<PhiClassParameter>,
        traits: Vec<(String,Vec<PhiType>)>,
        implementation: PhiImpl,
    ) -> PhiClass {
        PhiClass {
            name,
            type_parameters,
            parameters,
            traits,
            implementation,
        }
    }
    pub fn has_property(&self, property_name: String) -> Result<(), PhiError> {
        if !self
            .parameters
            .iter()
            .any(|x| *x.parameter.name == *property_name)
        {
            return Err(PhiError::new(
                format!(
                    "Class '{}' does not contain property '{}'",
                    self.name, property_name
                ),
                PhiErrorType::InvalidOperation,
            ));
        }
        Ok(())
    }
    pub fn get_property(&self, property_name: String) -> PhiType {
        self.parameters
            .iter()
            .find(|x| *x.parameter.name == *property_name)
            .unwrap()
            .parameter
            .type_
            .clone()
    }
    pub fn has_function(&self, property_name: String) -> Result<(), PhiError> {
        if !self
            .implementation
            .functions
            .iter()
            .any(|x| *x.name == *property_name)
        {
            return Err(PhiError::new(
                format!(
                    "Class '{}' does not contain function '{}'",
                    self.name, property_name
                ),
                PhiErrorType::InvalidOperation,
            ));
        }
        Ok(())
    }
    pub fn get_function(&self, property_name: String) -> PhiFunc {
        self.implementation
            .functions
            .iter()
            .find(|x| *x.name == *property_name)
            .unwrap()
            .clone()
    }

    pub fn setup(
        &mut self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
    ) -> Result<(), PhiError> {

        'outer: for parameter in self.parameters.iter() {
            match parameter.parameter.type_.clone() {
                PhiType::Custom(name, args) => {
                    for type_parameter in self.type_parameters.clone(){
                        if type_parameter.name == name{
                            continue 'outer;
                        }
                    }
                    let class = compiler.get_class(name)?;
                    if let Some(with) = parameter.with.clone() {
                        match with {
                            WithClause::Select(properties) => {
                                for with_entry in properties.iter() {
                                    if class.has_property(with_entry.clone()).is_ok() {
                                        let property = class.get_property(with_entry.clone());
                                        let func = PhiFunc::new(
                                            with_entry.clone(),
                                            vec![],
                                            vec![],
                                            property.clone(),
                                            PhiBlock::new(vec![
                                                PhiStmt::VarDecl(
                                                    parameter.parameter.name.clone(),
                                                    PhiExpr::PropertyQualifier(
                                                        String::from("this"),
                                                        parameter.parameter.name.clone(),
                                                    ),
                                                ),
                                                PhiStmt::Return(Some(PhiExpr::PropertyQualifier(
                                                    parameter.parameter.name.clone(),
                                                    with_entry.clone(),
                                                ))),
                                            ]),
                                            PhiFuncType::Default,
                                        );
                                        self.implementation.functions.push(func);
                                    }
                                    if class.has_function(with_entry.clone()).is_ok() {
                                        let func = class.get_function(with_entry.clone());
                                        self.implementation.functions.push(func);
                                    }
                                }
                            }
                            WithClause::All => {
                                for property in class.parameters.iter() {
                                    let func = PhiFunc::new(
                                        property.parameter.name.clone(),
                                        vec![],
                                        vec![],
                                        property.parameter.type_.clone(),
                                        PhiBlock::new(vec![
                                            PhiStmt::VarDecl(
                                                parameter.parameter.name.clone(),
                                                PhiExpr::PropertyQualifier(
                                                    String::from("this"),
                                                    parameter.parameter.name.clone(),
                                                ),
                                            ),
                                            PhiStmt::Return(Some(PhiExpr::PropertyQualifier(
                                                parameter.parameter.name.clone(),
                                                property.parameter.name.clone(),
                                            ))),
                                        ]),
                                        PhiFuncType::Default,
                                    );
                                    self.implementation.functions.push(func);
                                }
                                for function in class.implementation.functions.iter() {
                                    self.implementation.functions.push(function.clone());
                                }
                                
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        for trait_ in self.traits.iter() {
            let actual_trait = compiler.get_trait(trait_.0.clone())?;
            let actual_trait = actual_trait.pass_generics(compiler, module, trait_.1.clone())?;
            actual_trait.is_(compiler, PhiType::Custom(self.name.clone(), vec![]),&mut self.implementation)?;
        }
        self.implementation.setup(compiler, module, self.name.clone())
    }

    pub fn pass_generics(
        &self,
        compiler: &mut PhiCompiler,
        jit: &mut JITModule,
        type_args: Vec<PhiType>,
    ) -> Result<PhiClass, PhiError> {
        if type_args.len() == 0 {
            return Ok(self.clone());
        }
        let mut generics = setup_generics(compiler, jit, self.type_parameters.clone(), type_args.clone())?;
        let mut class = self.clone();
        class.name = format!(
            "{}<{}>",
            self.name,
            type_args
                .iter()
                .map(|x| x.to_string())
                .collect::<Vec<String>>()
                .join(",")
        );
        for trait_ in class.traits.iter_mut(){
            for type_ in (*trait_).1.iter_mut(){
                pass_generic(type_,generics.clone());
            }
        }
        for property in class.parameters.iter_mut() {
            pass_generic(&mut property.parameter.type_, generics.clone());
        }
        for function in class.implementation.functions.iter_mut() {
            for statement in function.block.statements.iter_mut() {
                statement.pass_generics(compiler, jit, generics.clone());
            }
            for parameter in function.parameters.iter_mut() {
                pass_generic(&mut parameter.type_, generics.clone());
            }
            pass_generic(&mut function.return_type, generics.clone());
        }
        compiler
            .modules
            .last_mut()
            .unwrap()
            .classes
            .insert(class.name.clone(), class.clone());
        class.setup(compiler, jit)?;
        Ok(class)
    }
}
impl PhiSized for PhiClass {
    fn size(&self, compiler: &PhiCompiler) -> Result<u32, PhiError> {
        let mut total_size = 0;
        for property in self.parameters.iter() {
            total_size += property.parameter.type_.size(compiler)?;
        }
        Ok(total_size)
    }
}
