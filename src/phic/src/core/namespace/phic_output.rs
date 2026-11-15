use cranelift_jit::JITModule;
use cranelift_module::FuncId;
use crate::core::namespace::phic_namespace::PhiCNamespace;

pub struct PhiCOutput<'a>{
    pub namespace: PhiCNamespace<'a>,
    pub jit: JITModule
}
impl <'a> PhiCOutput<'a> {
    pub fn new(namespace: PhiCNamespace<'a>, jit: JITModule) -> PhiCOutput<'a> {
        PhiCOutput{
            namespace,
            jit
        }
    }
    pub fn get_entry_point(&self) -> *const u8 {
        let func_id = self.namespace.functions.get("Main");
        self.jit.get_finalized_function(func_id.unwrap().id.unwrap())
    }
}