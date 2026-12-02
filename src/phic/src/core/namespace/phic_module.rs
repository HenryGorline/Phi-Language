use crate::core::function::phic_function::PhiCFunction;
use crate::core::value::object::phic_class::PhiCClass;
use indexmap::IndexMap;
use crate::core::function::phic_method::PhiCMethod;
use crate::core::value::object::phic_enum::{PhiCEnum};

#[derive(Clone,Debug)]
pub struct PhiCModule<'a> {
    pub name: &'a str,
    pub functions: IndexMap<&'a str,PhiCFunction<'a>>,
    pub classes: IndexMap<&'a str,PhiCClass<'a>>,
    pub enums: IndexMap<&'a str,PhiCEnum<'a>>,
    pub methods: IndexMap<&'a str,PhiCMethod<'a>>,
    pub field: IndexMap<&'a str,PhiCMethod<'a>>
}
pub struct PhiCModuleNode<'a> {
    pub name: &'a str,
    pub members: Vec<PhiCMember<'a>>
}
pub enum PhiCMember<'a>{
    Function(PhiCFunction<'a>),
    Class(PhiCClass<'a>),
    Enum(PhiCEnum<'a>),
    Method(PhiCMethod<'a>)
}
impl <'a> PhiCModule<'a> {
    pub fn new(name: &'a str) -> Self {
        Self {
            name,
            functions: IndexMap::new(),
            classes: IndexMap::new(),
            enums: IndexMap::new(),
            methods: IndexMap::new(),
            field: IndexMap::new()
        }
    }
}
impl <'a> PhiCModuleNode<'a> {
    pub fn new(name: &'a str, members: Vec<PhiCMember<'a>>) -> Self {
        Self {
            name,
            members
        }
    }
}