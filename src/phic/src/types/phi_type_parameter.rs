use indexmap::IndexMap;

use crate::types::phi_type::PhiType;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiTypeParameter {
    pub name: String,
    pub bound: Option<String>,
}
impl PhiTypeParameter {
    pub fn new(name: String,bound:Option<String>) -> PhiTypeParameter {
        PhiTypeParameter { name,bound }
    }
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