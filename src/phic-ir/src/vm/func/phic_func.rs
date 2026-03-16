use indexmap::IndexMap;

use crate::vm::func::phic_parameter::PhiCIRParameter;
use crate::vm::types::phic_type::PhiCIRType;
use crate::vm::phic_segment::PhiCSegment;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCIRFunc{
    pub name: String,
    pub parameters: IndexMap<String,PhiCIRParameter>,
    pub return_types: Vec<PhiCIRType>,
    pub segment:PhiCSegment
}
impl PhiCIRFunc{
    pub fn new(name:String,parameters:IndexMap<String,PhiCIRParameter>,return_types:Vec<PhiCIRType>,segment:PhiCSegment) -> Self {
        PhiCIRFunc{
            name,
            parameters,
            return_types,
            segment
        }
    }
}