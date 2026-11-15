use indexmap::IndexMap;
use crate::core::function::phic_function::PhiCFunction;
#[derive(Clone,Debug)]
pub struct PhiCNamespace<'a> {
    pub name: &'a str,
    pub functions: IndexMap<&'a str,PhiCFunction<'a>>
}
pub enum PhiCNamespaceMember<'a>{
    Function(PhiCFunction<'a>)
}
impl <'a> PhiCNamespace<'a> {
    pub fn new(name: &'a str) -> Self {
        Self {
            name,
            functions: IndexMap::new()
        }
    }
}