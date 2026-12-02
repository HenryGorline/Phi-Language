use cranelift_jit::JITModule;
use cranelift_module::FuncId;
use crate::core::namespace::phic_module::PhiCModule;

pub struct PhiCOutput<'a>{
    pub module: PhiCModule<'a>,
    pub jit: JITModule
}
impl <'a> PhiCOutput<'a> {
    pub fn new(module: PhiCModule<'a>, jit: JITModule) -> PhiCOutput<'a> {
        PhiCOutput{
            module,
            jit
        }
    }
    pub fn get_entry_point(&self) -> *const u8 {
        let func_id = self.module.functions.get("Main");
        self.jit.get_finalized_function(func_id.unwrap().id.unwrap())
    }
}