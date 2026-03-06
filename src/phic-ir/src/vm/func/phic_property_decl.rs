use crate::vm::{phic_segment::PhiCSegment, types::phic_type::PhiCIRType};

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCIRPropertyDecl{
    pub name: String,
    pub type_decl: PhiCIRType,
    pub getter:PhiCSegment,
    pub setter:PhiCSegment
}
impl PhiCIRPropertyDecl {
    pub fn new(name: String, type_decl: PhiCIRType, getter: PhiCSegment, setter: PhiCSegment) -> Self {
        PhiCIRPropertyDecl { name, type_decl, getter, setter }
    }
}