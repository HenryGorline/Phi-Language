
use indexmap::IndexMap;

use crate::object::{phi_class::PhiClass, phi_enum::PhiEnum, phi_trait::PhiTrait, };
use crate::func::phi_func::PhiFunc;

#[derive(Clone,Debug)]
pub struct PhiModule {
    pub name: String,

    pub decls: Vec<PhiDecl>,
    pub functions: IndexMap<String,PhiFunc>,
    pub classes: IndexMap<String,PhiClass>,
    pub enums: IndexMap<String,PhiEnum>,
    pub traits: IndexMap<String,PhiTrait>,
}
#[derive(Clone,Debug)]
pub enum PhiDecl{
    Func(PhiFunc),
    Class(PhiClass),
    Enum(PhiEnum),
    Trait(PhiTrait)
}
impl PhiModule {
    pub fn new(name:String, decls: Vec<PhiDecl>) -> PhiModule {
        PhiModule {
            name,
            decls,
            functions: IndexMap::new(),
            classes: IndexMap::new(),
            enums: IndexMap::new(),
            traits: IndexMap::new(),
        }
    }
}