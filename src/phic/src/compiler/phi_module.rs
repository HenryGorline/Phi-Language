
use indexmap::IndexMap;

use crate::{func::phi_func::PhiFunc, object::phi_class::PhiClass};
use crate::types::phi_type::PhiType;

#[derive(Clone,Debug)]
pub struct PhiModule {
    pub name: String,
    pub functions: IndexMap<String,PhiFunc>,
    pub classes: IndexMap<String,PhiClass>
}
#[derive(Clone,Debug)]
pub enum PhiDecl{
    Func(PhiFunc),
    Class(PhiClass),
}
impl PhiModule {
    pub fn new(name:String) -> PhiModule {
        PhiModule {
            name,
            functions: IndexMap::new(),
            classes: IndexMap::new()
        }
    }
}