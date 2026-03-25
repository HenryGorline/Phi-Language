use indexmap::IndexMap;

use crate::vm::{func::{phic_parameter::PhiCIRParameter}, phic_segment::PhiCSegment, types::phic_type::PhiCIRType};

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCIRInterface {
    pub name: String,
    pub functions: IndexMap<String,PhiCIRInterfaceFunc>
}
#[derive(Clone,Debug,PartialEq)]
pub struct PhiCIRInterfaceFunc{
    pub name: String,
    pub parameters: IndexMap<String,PhiCIRParameter>,
    pub return_types: Vec<PhiCIRType>,
}
impl PhiCIRInterfaceFunc {
    pub fn new(name: String, parameters: IndexMap<String,PhiCIRParameter>,return_types:Vec<PhiCIRType>) -> Self {
        PhiCIRInterfaceFunc{
            name,
            parameters,
            return_types
        }
    }
}
impl PhiCIRInterface {
    pub fn new(name:String,functions:IndexMap<String,PhiCIRInterfaceFunc>) -> Self {
        PhiCIRInterface{
            name,
            functions
        }
    }
}