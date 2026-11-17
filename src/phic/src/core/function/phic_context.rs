use std::collections::HashMap;
use cranelift::codegen::ir::FuncRef;
use cranelift::frontend::FunctionBuilder;
use cranelift_jit::JITModule;
use cranelift_module::Module;
use crate::core::function::phic_function::PhiCFunction;
use crate::core::symbol::phic_symbol_table::PhiCSymbolTable;
use crate::core::value::phic_type::PhiCType;

pub struct PhiCContext<'a> {
    pub name: &'a str,
    pub context_type: PhiCContextType,
    pub symbols: PhiCSymbolTable<'a>,
    pub return_type: Option<PhiCType<'a>>,
    pub references: HashMap<&'a str,FuncRef>
}
#[derive(Clone, Debug, PartialEq)]
pub enum PhiCContextType{
    Global,
    Implementation
}
impl <'a> PhiCContext<'a> {
    pub fn new(name: &'a str, context_type: PhiCContextType, symbols: PhiCSymbolTable<'a>, return_type: Option<PhiCType<'a>>) -> PhiCContext<'a>{
        Self {
            name,
            context_type,
            symbols,
            return_type,
            references: HashMap::new()
        }
    }
    pub fn get_reference(&mut self, module: &mut JITModule,builder: &mut FunctionBuilder,func:PhiCFunction<'a>) -> FuncRef {
        if let Some(cached_reference) = self.references.get(&func.name) {
            *cached_reference
        } else {
            let id = func.id.unwrap();
            let reference = module.declare_func_in_func(id,builder.func);
            self.references.insert(func.name, reference);
            reference

        }
    }
}