use crate::core::function::phic_function::PhiCFunction;
use crate::core::value::object::phic_class::PhiCClass;
use indexmap::IndexMap;
use crate::core::function::phic_method::PhiCMethod;
use crate::core::value::object::phic_field::{PhiCField};

#[derive(Clone,Debug)]
pub struct PhiCNamespace<'a> {
    pub name: &'a str,
    pub functions: IndexMap<&'a str,PhiCFunction<'a>>,
    pub classes: IndexMap<&'a str,PhiCClass<'a>>,
    pub fields: IndexMap<&'a str,PhiCField<'a>>,
    pub methods: IndexMap<&'a str,PhiCMethod<'a>>
}
pub enum PhiCNamespaceMember<'a>{
    Function(PhiCFunction<'a>),
    Class(PhiCClass<'a>),
    Field(PhiCField<'a>),
    Method(PhiCMethod<'a>)
}
impl <'a> PhiCNamespace<'a> {
    pub fn new(name: &'a str) -> Self {
        Self {
            name,
            functions: IndexMap::new(),
            classes: IndexMap::new(),
            fields: IndexMap::new(),
            methods: IndexMap::new(),
        }
    }
}