
use indexmap::IndexMap;

use crate::func::phi_func::PhiFunc;

#[derive(Clone,Debug)]
pub struct PhiModule {
    pub name: String,
    pub functions: IndexMap<String,PhiFunc>
}
#[derive(Clone,Debug)]
pub enum PhiDecl{
    Func(PhiFunc)
}
impl PhiModule {
    pub fn new(name:String) -> PhiModule {
        PhiModule {
            name,
            functions: IndexMap::new(),
        }
    }
}