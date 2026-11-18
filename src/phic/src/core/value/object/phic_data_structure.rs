use cranelift::frontend::FunctionBuilder;
use cranelift_jit::JITModule;
use crate::core::ast::phic_expr::PhiCExpr;
use crate::core::error::phic_error::PhiCError;
use crate::core::function::phic_context::PhiCContext;
use crate::core::phic_compiler::PhiCCompiler;
use crate::core::value::object::phic_property::PhiCProperty;
use crate::core::value::phic_value::PhiCValue;

pub trait PhiCDataStructure<'a>{
    fn size(&self) -> usize;
    fn find(&self, name: &'a str) -> Result<(PhiCProperty<'a>,usize),PhiCError>;
    fn instantiate(&self,compiler:&mut PhiCCompiler<'a>,jit:&mut JITModule,context:&mut PhiCContext<'a>,builder:&mut FunctionBuilder,args:Vec<PhiCExpr<'a>>) -> Result<PhiCValue<'a>,PhiCError>;
}