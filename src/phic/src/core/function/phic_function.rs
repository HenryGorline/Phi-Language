use cranelift_module::FuncId;
use crate::core::ast::phic_block::PhiCBlock;
use crate::core::ast::phic_parameter::PhiCParameter;
use crate::core::value::phic_type::PhiCType;

#[derive(Clone,Debug)]
pub struct PhiCFunction<'a> {
    pub name: &'a str,
    pub parameters: Vec<PhiCParameter<'a>>,
    pub return_type: Option<PhiCType<'a>>,
    pub block: PhiCBlock<'a>,
    pub id: Option<FuncId>
}
impl <'a>PhiCFunction<'a>{
    pub fn new(name: &'a str, parameters: Vec<PhiCParameter<'a>>, return_type: Option<PhiCType<'a>>, block: PhiCBlock<'a>) -> PhiCFunction<'a> {
        Self {
            name,
            parameters,
            return_type,
            block,
            id: None
        }
    }
}