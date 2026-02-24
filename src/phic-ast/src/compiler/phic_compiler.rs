use std::collections::HashMap;
use phic_ir::types::phic_type_decl::PhiCTypeDecl;
use phic_ir::vm::phic_vm::PhiCVM;
use crate::ast::phic_block::PhiCBlock;

#[derive(Debug)]
pub struct PhiCCompiler<'a>{
    pub vm: PhiCVM<'a>
}
impl<'a> PhiCCompiler<'a>{
    pub fn new() -> PhiCCompiler<'a>{
        PhiCCompiler{
            vm: PhiCVM::new()
        }
    }
    pub fn declare_function(&mut self,name:&'a str,params: HashMap<&'a str,PhiCTypeDecl>,return_types:Vec<PhiCTypeDecl>,block:PhiCBlock<'a>){

    }
}