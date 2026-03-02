use phic_ir::cranelift_jit::JITModule;
use phic_ir::vm::phic_module::PhiCModule;
use crate::ast::phic_ast_error::PhiCASTError;
use crate::ast::phic_func::PhiCFunc;
use crate::ast::phic_member::{PhiCMember, PhiCModuleNode};

pub struct PhiCCompiler<'a>{
    pub modules: Vec<PhiCModule<'a>>
}
impl<'a> PhiCCompiler<'a>{
    pub fn new() -> PhiCCompiler<'a>{
        PhiCCompiler{
            modules: vec![],
        }
    }
    pub fn declare_module(&mut self,jit:&mut JITModule,module_node:PhiCModuleNode<'a>){
        let mut module = PhiCModule::new(module_node.name);
        for member in module_node.members.iter() {
            match member {
                PhiCMember::Function(func) => {
                    println!("Declaring function {:?}",func.block);
                    self.declare_function(&mut module,jit,func.clone()).unwrap();
                }
            }
        }
        self.modules.push(module);
    }
    pub fn declare_function(&mut self,module:&mut PhiCModule<'a>,jit:&mut JITModule,func:PhiCFunc<'a>) -> Result<(),PhiCASTError>{
        let segment = func.block.compile()?;
        module.declare_function(jit,func.name,func.args,vec![func.return_type],segment);
        Ok(())
    }
}