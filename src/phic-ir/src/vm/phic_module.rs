
use cranelift_module::FuncId;
use indexmap::IndexMap;
use crate::vm::{func::phic_func::PhiCIRFunc, object::phic_class::PhiCIRClass};
use crate::vm::object::phic_struct::{PhiCIRStruct};

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCIRModule {
    pub name: String,
    pub functions: IndexMap<String, PhiCIRFunc>,
    pub function_ids: IndexMap<String, FuncId>,
    
    pub structs: IndexMap<String, PhiCIRStruct>,
    pub classes: IndexMap<String, PhiCIRClass>,
}
impl  PhiCIRModule {
    pub fn new(name: String) -> Self {
        PhiCIRModule {
            name,
            functions: IndexMap::new(),
            function_ids: IndexMap::new(),
            structs: IndexMap::new(),
            classes: IndexMap::new(),
        }
    }
    pub fn of(name: String, functions: IndexMap<String, PhiCIRFunc>, structs: IndexMap<String, PhiCIRStruct>, classes: IndexMap<String, PhiCIRClass>) -> Self {
        PhiCIRModule {
            name,
            functions,
            function_ids: IndexMap::new(),
            structs,
            classes,
        }
    }
}