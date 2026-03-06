
use cranelift_module::FuncId;
use indexmap::IndexMap;
use crate::vm::{func::phic_func::PhiCIRFunc, object::phic_class::PhiCIRClass};
use crate::vm::object::phic_record::PhiCIRRecord;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCIRModule {
    pub name: String,
    pub functions: IndexMap<String, PhiCIRFunc>,
    pub function_ids: IndexMap<String, FuncId>,
    
    pub records: IndexMap<String, PhiCIRRecord>,
    pub classes: IndexMap<String, PhiCIRClass>,
}
impl  PhiCIRModule {
    pub fn new(name: String) -> Self {
        PhiCIRModule {
            name,
            functions: IndexMap::new(),
            function_ids: IndexMap::new(),
            records: IndexMap::new(),
            classes: IndexMap::new(),
        }
    }
}