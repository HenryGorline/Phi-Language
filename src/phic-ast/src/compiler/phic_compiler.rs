use std::collections::HashMap;
use phic_ir::vm::types::phic_type_decl::PhiCIRType<'a>;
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
}