use indexmap::IndexMap;

use crate::vm::types::phic_type::PhiCIRType;
use crate::vm::phic_segment::PhiCSegment;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCIRFunc{
    pub name: String,
    pub parameters: IndexMap<String,PhiCIRType>,
    pub return_types: Vec<PhiCIRType>,
    pub segment:PhiCSegment
}
impl PhiCIRFunc{
    pub fn new(name:String,parameters:IndexMap<String,PhiCIRType>,return_types:Vec<PhiCIRType>,segment:PhiCSegment) -> Self {
        PhiCIRFunc{
            name,
            parameters,
            return_types,
            segment
        }
    }
}