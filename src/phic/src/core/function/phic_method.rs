use crate::core::ast::phic_block::PhiCBlock;
use crate::core::ast::phic_parameter::PhiCParameter;
use crate::core::function::phic_function::PhiCFunction;
use crate::core::value::phic_type::PhiCType;

#[derive(Clone,Debug)]
pub struct PhiCMethod<'a>{
    pub type_: &'a str,
    pub func : PhiCFunction<'a>
}
impl <'a> PhiCMethod<'a> {
    pub fn new(type_:&'a str,name: &'a str, parameters: Vec<PhiCParameter<'a>>, return_type: Option<PhiCType<'a>>, block: PhiCBlock<'a>) -> PhiCMethod<'a> {
        Self {
            type_,
            func: PhiCFunction::new(name,parameters,return_type,block)
        }
    }
}