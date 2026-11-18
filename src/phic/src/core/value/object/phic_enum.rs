use cranelift::frontend::FunctionBuilder;
use cranelift_jit::JITModule;
use indexmap::IndexMap;
use crate::core::ast::phic_expr::PhiCExpr;
use crate::core::error::phic_error::PhiCError;
use crate::core::function::phic_context::PhiCContext;
use crate::core::phic_compiler::PhiCCompiler;
use crate::core::phic_tests::PhiCTests;
use crate::core::value::object::phic_class::{PhiCClass, PhiCProperty};
use crate::core::value::object::phic_data_structure::PhiCDataStructure;
use crate::core::value::phic_value::PhiCValue;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCEnum<'a> {
    pub name: &'a str,
    pub properties: IndexMap<&'a str, PhiCProperty<'a>>,
}
impl <'a> PhiCEnum<'a> {
    pub fn new(name:&'a str,properties:IndexMap<&'a str, PhiCProperty<'a>>) -> PhiCEnum<'a> {
        PhiCEnum{
            name,
            properties
        }
    }
}
impl<'a> PhiCDataStructure<'a> for PhiCEnum<'a> {
    fn size(&self) -> usize {
        self.properties.values().map(|x|x.type_decl.size()).max().unwrap()
    }

    fn find(&self, name: &'a str) -> Result<(PhiCProperty<'a>, usize), PhiCError> {
        if let Some(property) = self.properties.get(name){
            return Ok((property.clone(),0))
        }
        Err(PhiCTests::err_unknown_property(name,self.name))
    }

    fn instantiate(&self, compiler: &mut PhiCCompiler<'a>, jit: &mut JITModule, context: &mut PhiCContext<'a>, builder: &mut FunctionBuilder, args: Vec<PhiCExpr<'a>>) -> Result<PhiCValue<'a>, PhiCError> {
        todo!()
    }
}