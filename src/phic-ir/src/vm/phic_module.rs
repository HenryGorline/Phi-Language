
use cranelift_module::FuncId;
use indexmap::IndexMap;
use crate::vm::{func::phic_func::PhiCIRFunc, object::phic_class::PhiCIRClass};
use crate::vm::object::phic_record::PhiCIRRecord;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCIRModule<'a> {
    pub name: &'a str,
    pub functions: IndexMap<&'a str, PhiCIRFunc<'a>>,
    pub function_ids: IndexMap<&'a str, FuncId>,
    
    pub records: IndexMap<&'a str, PhiCIRRecord<'a>>,
    pub classes: IndexMap<&'a str, PhiCIRClass<'a>>,
}
impl <'a> PhiCIRModule<'a> {
    pub fn new(name: &'a str) -> Self {
        PhiCIRModule {
            name,
            functions: IndexMap::new(),
            function_ids: IndexMap::new(),
            records: IndexMap::new(),
            classes: IndexMap::new(),
        }
    }
}