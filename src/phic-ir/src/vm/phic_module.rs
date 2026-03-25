
use cranelift_module::FuncId;
use indexmap::IndexMap;
use crate::vm::object::phic_interface::PhiCIRInterface;
use crate::vm::{func::phic_func::PhiCIRFunc};
use crate::vm::object::phic_class::PhiCIRClass;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCIRModule {
    pub name: String,
    pub functions: IndexMap<String, PhiCIRFunc>,
    pub function_ids: IndexMap<String, FuncId>,
    
    pub classes: IndexMap<String, PhiCIRClass>,
    pub interfaces: IndexMap<String, PhiCIRInterface>
}
impl  PhiCIRModule {
    pub fn new(name: String) -> Self {
        PhiCIRModule {
            name,
            functions: IndexMap::new(),
            function_ids: IndexMap::new(),
            classes: IndexMap::new(),
            interfaces: IndexMap::new()
        }
    }
    pub fn of(name: String, functions: IndexMap<String, PhiCIRFunc>, classes: IndexMap<String, PhiCIRClass>) -> Self {
        PhiCIRModule {
            name,
            functions,
            function_ids: IndexMap::new(),
            classes,
            interfaces: IndexMap::new(),
        }
    }
}