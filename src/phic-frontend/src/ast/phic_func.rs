use phic_ir::{indexmap::IndexMap, vm::types::phic_type::PhiCIRType};

use crate::ast::phic_block::PhiCBlock;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCFunc<'a>{
    pub name: &'a str,
    pub args: IndexMap<&'a str,PhiCIRType<'a>>,
    pub return_type: PhiCIRType<'a>,
    pub block: PhiCBlock<'a>,
}
impl <'a>PhiCFunc<'a> {
    pub fn new(name: &'a str, args: IndexMap<&'a str,PhiCIRType<'a>>, return_type: PhiCIRType<'a>, block: PhiCBlock<'a>) -> Self {
        PhiCFunc{name,args,return_type,block}
    }
}