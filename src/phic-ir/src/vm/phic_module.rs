use std::collections::HashMap;

use cranelift_module::FuncId;

use crate::vm::{func::phic_func::PhiCIRFunc, object::phic_class::PhiCIRClass};
use crate::vm::object::phic_record::PhiCIRRecord;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCIRModule<'a> {
    pub name: &'a str,
    pub functions: HashMap<&'a str, PhiCIRFunc<'a>>,
    pub function_ids: HashMap<&'a str, FuncId>,
    
    pub records: HashMap<&'a str, PhiCIRRecord<'a>>,
    pub classes: HashMap<&'a str, PhiCIRClass<'a>>,
}
impl <'a> PhiCIRModule<'a> {
    pub fn new(name: &'a str) -> Self {
        PhiCIRModule {
            name,
            functions: HashMap::new(),
            function_ids: HashMap::new(),
            records: HashMap::new(),
            classes: HashMap::new(),
        }
    }
}