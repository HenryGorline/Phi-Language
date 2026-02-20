use crate::types::phic_type::PhiCType;
use crate::vm::ir::phic_identifier::PhiCIdentifier;
use crate::vm::phic_segment::PhiCSegment;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCIRFunc<'a>{
    pub name: PhiCIdentifier<'a>,
    pub parameters: &'a [PhiCType],
    pub return_types: &'a [PhiCType],
    pub segment:PhiCSegment<'a>
}
impl <'a>PhiCIRFunc<'a>{
    pub fn new(name:PhiCIdentifier<'a>,parameters:&'a [PhiCType],return_types:&'a [PhiCType],segment:PhiCSegment<'a>) -> Self {
        PhiCIRFunc{
            name,
            parameters,
            return_types,
            segment
        }
    }
}