use indexmap::IndexMap;

use crate::types::phic_type_decl::PhiCTypeDecl;
use crate::vm::ir::phic_identifier::PhiCIdentifier;
use crate::vm::phic_segment::PhiCSegment;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCIRFunc<'a>{
    pub name: PhiCIdentifier<'a>,
    pub parameters: IndexMap<PhiCIdentifier<'a>,PhiCTypeDecl>,
    pub return_types: Vec<PhiCTypeDecl>,
    pub segment:PhiCSegment<'a>
}
impl <'a>PhiCIRFunc<'a>{
    pub fn new(name:PhiCIdentifier<'a>,parameters:IndexMap<PhiCIdentifier<'a>,PhiCTypeDecl>,return_types:Vec<PhiCTypeDecl>,segment:PhiCSegment<'a>) -> Self {
        PhiCIRFunc{
            name,
            parameters,
            return_types,
            segment
        }
    }
}