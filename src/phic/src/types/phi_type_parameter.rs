use cranelift_jit::JITModule;
use indexmap::IndexMap;
use crate::compiler::phi_compiler::PhiCompiler;
use crate::error::phi_error::{PhiError, PhiErrorType};
use crate::types::phi_type::PhiType;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiTypeParameter {
    pub name: String,
    pub bound: Option<Vec<(String,Vec<PhiType>)>>,
}
impl PhiTypeParameter {
    pub fn new(name: String,bound:Option<Vec<(String,Vec<PhiType>)>>) -> PhiTypeParameter {
        PhiTypeParameter { name,bound }
    }
}
pub fn setup_generics(compiler:&mut PhiCompiler,module:&mut JITModule,type_parameters:Vec<PhiTypeParameter>,type_args:Vec<PhiType>) -> Result<IndexMap<String, PhiType>,PhiError> {
    let mut generics = IndexMap::new();
    for (index, type_parameter) in type_parameters.iter().enumerate() {
        if let Some(bounds) = type_parameter.bound.clone() {
            for bound in bounds.iter() {
                let trait_ = compiler.get_trait(bound.0.clone())?;
                let trait_ = trait_.pass_generics(compiler, module, type_args.clone())?;
                match type_args[index].clone() {
                    PhiType::Custom(name, _) =>{
                        let mut class = compiler.get_class(name.clone())?;
                        trait_.is_(compiler, type_args[index].clone(),&mut class.implementation)?;
                    }
                    _ => {
                        return Err(PhiError::new(
                            format!("Type {} does not implement trait {}", type_args[index].to_string(), bound.0.clone()),
                            PhiErrorType::InvalidDeclaration,
                        ))
                    }
                }
            }

        }
        generics.insert(type_parameter.name.clone(), type_args[index].clone());
    }
    Ok(generics)
}
pub fn pass_generic(type_:&mut PhiType, generic_map: IndexMap<String,PhiType>) {
    match type_ {
        PhiType::Custom(name,types_) => {
            if let Some(replacement) = generic_map.get(name) {
                *type_ = replacement.clone();
            }
            else {
                for type_arg in types_.iter_mut(){
                    pass_generic(type_arg, generic_map.clone());
                }
            }
        },
        PhiType::Ref(pointer_data) => {
            pass_generic(&mut pointer_data.type_, generic_map);
        },
        PhiType::Array(array_data) => {
            pass_generic(&mut *array_data, generic_map);
        },

        _ => {}
    }
}