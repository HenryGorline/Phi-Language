use crate::core::function::phic_function::PhiCFunction;
use crate::core::value::data::phic_struct::{PhiCStruct};
use indexmap::IndexMap;
use crate::core::function::phic_method::PhiCMethod;
use crate::core::value::data::phic_class::PhiCClass;
use crate::core::value::data::phic_enum::{PhiCEnum};
use crate::core::value::data::phic_trait::PhiCTrait;

#[derive(Clone,Debug)]
pub struct PhiCModule<'a> {
    pub name: &'a str,
    pub functions: IndexMap<&'a str,PhiCFunction<'a>>,
    pub structs: IndexMap<&'a str,PhiCStruct<'a>>,
    pub enums: IndexMap<&'a str,PhiCEnum<'a>>,
    pub classes: IndexMap<&'a str,PhiCClass<'a>>,

}
pub enum PhiCMember<'a>{
    Function(PhiCFunction<'a>),
    Struct(PhiCStruct<'a>),
    Enum(PhiCEnum<'a>),
    Class(PhiCClass<'a>),
}
impl <'a> PhiCModule<'a> {
    pub fn new(name: &'a str) -> Self {
        Self {
            name,
            functions: IndexMap::new(),
            structs: IndexMap::new(),
            enums: IndexMap::new(),
            classes: IndexMap::new(),
        }
    }
}
pub struct PhiCRoot<'a> {
    pub name: &'a str,
    pub members: Vec<PhiCMember<'a>>
}
impl <'a> PhiCRoot<'a> {
    pub fn new(name: &'a str, members: Vec<PhiCMember<'a>>) -> Self {
        Self {
            name,
            members
        }
    }
}