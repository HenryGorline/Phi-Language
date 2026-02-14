use std::collections::HashMap;
use cranelift::codegen::ir::FuncRef;
use cranelift::frontend::FunctionBuilder;
use cranelift_jit::JITModule;
use cranelift_module::Module;
use crate::func::phi_func::PhiFunc;
use crate::sym::phi_symbol_table::PhiSymbolTable;
use crate::types::phi_type::PhiType;
#[derive(Clone, Debug)]
pub struct PhiFuncContext{
    pub context_type: PhiContextType,
    pub return_type: PhiType,
    pub symbols:PhiSymbolTable,
    pub func_refs: HashMap<String,FuncRef>
}
impl PhiFuncContext{
    pub fn new(context_type: PhiContextType,return_type:PhiType,symbols: PhiSymbolTable) -> PhiFuncContext {
        PhiFuncContext{
            context_type,
            return_type,
            symbols,
            func_refs: HashMap::new()
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum PhiContextType{
    Global,
    Impl
}
pub fn get_function_reference(module: &mut JITModule,context: &mut PhiFuncContext,builder: &mut FunctionBuilder,func:PhiFunc) -> FuncRef {
    if let Some(cached_reference) = context.func_refs.get(&func.name) {
        *cached_reference
    } else {
        let id = func.id.unwrap();
        let reference = module.declare_func_in_func(id,builder.func);
        context.func_refs.insert(func.name.to_string(), reference);
        reference

    }
}