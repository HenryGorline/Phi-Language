use std::alloc::Layout;
use std::collections::HashMap;
use crate::types::phic_type_def::PhiCTypeDef;
use crate::types::phic_type_layout::PhiCTypeLayout;
use crate::vm::ir::phic_identifier::PhiCIdentifier;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCTypeDecl<'a>{
    pub name: PhiCIdentifier<'a>,
    pub properties: HashMap<PhiCIdentifier<'a>, PhiCTypeDef<'a>>,
}
impl <'a>PhiCTypeDecl<'a>{
    pub fn new(name:&'a str, properties: HashMap<PhiCIdentifier<'a>, PhiCTypeDef<'a>>) -> PhiCTypeDecl<'a> {
        PhiCTypeDecl{
            name: PhiCIdentifier::new(name),
            properties
        }
    }
    pub fn create_type_definition(&self){

    }
}
