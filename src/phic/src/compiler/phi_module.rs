
use indexmap::IndexMap;

use crate::{func::phi_func::PhiFunc, object::phi_class::PhiClass};
use crate::object::phi_enum::PhiEnum;

#[derive(Clone,Debug)]
pub struct PhiModule {
    pub name: String,
    pub functions: IndexMap<String,PhiFunc>,
    pub classes: IndexMap<String,PhiClass>,
    pub enums: IndexMap<String,PhiEnum>
}
#[derive(Clone,Debug)]
pub enum PhiDecl{
    Func(PhiFunc),
    Class(PhiClass),
    Enum(PhiEnum)
}
impl PhiModule {
    pub fn new(name:String) -> PhiModule {
        PhiModule {
            name,
            functions: IndexMap::new(),
            classes: IndexMap::new(),
            enums: IndexMap::new()
        }
    }
}