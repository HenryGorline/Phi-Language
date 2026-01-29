
use cranelift_jit::JITModule;
use indexmap::IndexMap;

use crate::compiler::phi_compiler::PhiCompiler;
use crate::object::phi_object::PhiObject;
use crate::object::phi_sized::PhiSized;
use crate::error::phi_error::PhiError;
use crate::stmt::phi_stmt::PhiStmt;
use crate::types::phi_type::PhiType;
use crate::types::phi_type_parameter::{PhiTypeParameter, pass_generic};

#[derive(Clone, Debug, PartialEq)]
pub struct PhiClass {
    pub name: String,

    pub type_parameters: Vec<PhiTypeParameter>,

    pub object: PhiObject,
}
impl PhiClass {
    pub fn new(
        name:String,
        type_parameters:Vec<PhiTypeParameter>,
        object: PhiObject,
    ) -> PhiClass {
        PhiClass {
            name,
            type_parameters,
            object,
            
        }
    }
    pub fn pass_generics(&self, compiler:&mut PhiCompiler, jit:&mut JITModule, type_args:Vec<PhiType>) -> Result<PhiClass,PhiError>{
        if type_args.len() == 0{
            return Ok(self.clone());
        }
        let mut generics = IndexMap::new();
        for (index,type_parameter) in self.type_parameters.iter().enumerate(){
            generics.insert(type_parameter.name.clone(),type_args[index].clone());
        }
        let mut class = self.clone();
        class.name = format!("{}<{}>",self.name,type_args.iter().map(|x| x.to_string()).collect::<Vec<String>>().join(","));
        for property in class.object.properties.iter_mut(){
            pass_generic(&mut property.type_, generics.clone());
        }
        for function in class.object.implementation.functions.iter_mut(){
            for statement in function.block.statements.iter_mut(){
                statement.pass_generics(compiler,jit,generics.clone());
            }
            for parameter in function.parameters.iter_mut(){
                pass_generic(&mut parameter.type_, generics.clone());
            }
            pass_generic(&mut function.return_type, generics.clone());
        }
        compiler.modules.last_mut().unwrap().classes.insert(class.name.clone(),class.clone());
        class.object.implementation.setup(compiler,jit, class.name.clone())?;
        Ok(class)
    }
}
impl PhiSized for PhiClass {
    fn size(&self, compiler: &PhiCompiler) -> Result<u32, PhiError> {
        let mut total_size = 0;
        for property in self.object.properties.iter() {
            total_size += property.type_.size(compiler)?;
        }
        Ok(total_size)
    }
}