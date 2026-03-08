use indexmap::IndexMap;

use crate::vm::types::phic_type::PhiCIRType;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCIRExternFunc{
    pub name: String,
    pub parameters: IndexMap<String,PhiCIRType>,
    pub return_types: Vec<PhiCIRType>,
    pub ptr : *const u8
}
impl PhiCIRExternFunc{
    pub fn new(name:String,parameters:IndexMap<String,PhiCIRType>,return_types:Vec<PhiCIRType>,ptr:*const u8) -> Self {
        PhiCIRExternFunc{
            name,
            parameters,
            return_types,
            ptr
        }
    }
}