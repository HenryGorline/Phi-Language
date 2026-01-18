use indexmap::IndexMap;
use crate::compiler::compiler::PhiCompiler;
use crate::object::phi_impl::PhiImpl;
use crate::sym::phi_parameter::PhiParameter;
use crate::types::phi_type::PhiType;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiObject {
    pub properties: Vec<PhiParameter>,
    pub implementation: PhiImpl,
}
impl PhiObject {
    pub fn new(properties:Vec<PhiParameter>,implementation:PhiImpl) -> PhiObject {
        PhiObject {
            properties,
            implementation
        }
    }
    pub fn pass_generics(&mut self,type_args: IndexMap<String,PhiType>)  {
        for property in self.properties.iter_mut() {
            pass_type(&mut property.type_,type_args.clone());
        }
        for function in self.implementation.functions.iter_mut(){
            for parameter in function.parameters.iter_mut(){
                pass_type(&mut parameter.type_,type_args.clone());
            }
            pass_type(&mut function.return_type,type_args.clone());
        }
    }
}
pub fn pass_type(type_:&mut PhiType,generics:IndexMap<String,PhiType>){
    match type_{
        PhiType::Generic(name) =>{
            if generics.contains_key(name) {
                *type_ = generics.get(name).unwrap().clone();
            }
        }
        _ =>{

        }
    }
}
pub fn generic_name_mangle(name:String,type_args:Vec<PhiType>) -> String{
    if type_args.len() > 0 {
        format!("{}<{}>",name,type_args.iter().map(|arg| arg.to_string()).collect::<Vec<String>>().join(","))
    } else {
        format!("{}",name)
    }
}