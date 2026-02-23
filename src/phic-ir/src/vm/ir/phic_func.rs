use crate::types::phic_type_def::PhiCTypeDef;
use crate::vm::ir::phic_identifier::PhiCIdentifier;
use crate::vm::phic_segment::PhiCSegment;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCIRFunc<'a>{
    pub name: PhiCIdentifier<'a>,
    pub parameters: Vec<PhiCTypeDef>,
    pub return_types: Vec<PhiCTypeDef>,
    pub segment:PhiCSegment<'a>
}
impl <'a>PhiCIRFunc<'a>{
    pub fn new(name:PhiCIdentifier<'a>,parameters:Vec<PhiCTypeDef>,return_types:Vec<PhiCTypeDef>,segment:PhiCSegment<'a>) -> Self {
        PhiCIRFunc{
            name,
            parameters,
            return_types,
            segment
        }
    }
}