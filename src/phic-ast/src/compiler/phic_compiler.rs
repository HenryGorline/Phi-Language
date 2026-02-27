use std::collections::HashMap;
use phic_ir::cranelift_jit::JITModule;
use phic_ir::indexmap::IndexMap;
use phic_ir::vm::types::phic_type::PhiCIRType;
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
    pub fn declare_function(&mut self,module:&mut JITModule,name:&'a str, map:IndexMap<&'a str,PhiCIRType<'a>>,return_type:PhiCIRType<'a>,block:PhiCBlock<'a>) -> Result<(),String>{
        let segment = block.compile()?;
        self.vm.declare_function(module,name,map,vec![return_type],segment);
        Ok(())
    }
}