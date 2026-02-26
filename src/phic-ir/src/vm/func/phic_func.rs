use indexmap::IndexMap;

use crate::vm::types::phic_type_decl::PhiCIRType;
use crate::vm::phic_segment::PhiCSegment;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCIRFunc<'a>{
    pub name: &'a str,
    pub parameters: IndexMap<&'a str,PhiCIRType<'a>>,
    pub return_types: Vec<PhiCIRType<'a>>,
    pub segment:PhiCSegment<'a>
}
impl <'a>PhiCIRFunc<'a>{
    pub fn new(name:&'a str,parameters:IndexMap<&'a str,PhiCIRType<'a>>,return_types:Vec<PhiCIRType<'a>>,segment:PhiCSegment<'a>) -> Self {
        PhiCIRFunc{
            name,
            parameters,
            return_types,
            segment
        }
    }
}