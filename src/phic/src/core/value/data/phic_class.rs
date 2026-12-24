use indexmap::IndexMap;
use crate::core::error::phic_error::{PhiCError, PhiCErrorType};
use crate::core::function::phic_method::PhiCMethod;

#[derive(Clone, Debug)]
pub struct PhiCClass<'a>{
    pub name: &'a str,
    pub class_type: PhiCClassType,
    pub type_parameters: IndexMap<&'a str,Option<i64>>,
    pub methods: IndexMap<&'a str,PhiCMethod<'a>>
}
#[derive(Clone, Debug, PartialEq)]
pub enum PhiCClassType{
    Explicit,
    Implicit
}

impl <'a>PhiCClass<'a>{
    pub fn new(name: &'a str, class_type: PhiCClassType, type_parameters: IndexMap<&'a str,Option<i64>>,methods: IndexMap<&'a str,PhiCMethod<'a>>) -> Self{
        PhiCClass{
            name,
            class_type,
            type_parameters,
            methods
        }
    }
    pub fn inherit(&mut self, classes:Vec<PhiCClass<'a>>) -> Result<(),PhiCError> {
        for class in classes{
            for type_parameter in class.type_parameters{
                for type_key in self.type_parameters.keys(){
                    if *type_key == type_parameter.0{
                        return Err(PhiCError::new(PhiCErrorType::InvalidAssignment,format!("Cannot inherit type parameter '{}' from component '{}' when it already exists in '{}'",type_parameter.0,class.name,type_key)));
                    }
                }
                self.type_parameters.insert(type_parameter.0,type_parameter.1);
            }
            for method in class.methods{
                for method_key in self.methods.keys(){
                    if *method_key == method.0{
                        return Err(PhiCError::new(PhiCErrorType::InvalidAssignment,format!("Cannot inherit type parameter '{}' from component '{}' when it already exists in '{}'",method.0,class.name,method_key)));
                    }
                }
                self.methods.insert(method.0,method.1);
            }
        }
        Ok(())
    }
}