use cranelift::frontend::FunctionBuilder;
use cranelift::prelude::{InstBuilder, MemFlags};
use cranelift::prelude::types::I64;
use cranelift_jit::JITModule;
use indexmap::IndexMap;
use crate::core::ast::phic_expr::PhiCExpr;
use crate::core::error::phic_error::{PhiCError, PhiCErrorType};
use crate::core::function::phic_context::PhiCContext;
use crate::core::phic_compiler::PhiCCompiler;
use crate::core::phic_runtime::call_phi_c_alloc;
use crate::core::phic_tests::PhiCTests;
use crate::core::value::phic_type::PhiCType;
use crate::core::value::phic_value::PhiCValue;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCClass<'a> {
    pub name: &'a str,
    pub properties: IndexMap<&'a str, PhiCProperty<'a>>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct PhiCProperty<'a> {
    pub type_decl: PhiCType<'a>
}
impl<'a> PhiCProperty<'a>{
    pub fn new(type_decl:PhiCType<'a>) -> PhiCProperty<'a>{
        PhiCProperty{
            type_decl
        }
    }
}
impl <'a> PhiCClass<'a> {
    pub fn new(name:&'a str,properties:IndexMap<&'a str, PhiCProperty<'a>>) -> PhiCClass<'a> {
        PhiCClass{
            name,
            properties
        }
    }
    pub fn size(&self) -> usize{
        let mut size = 0;
        for property in self.properties.clone(){
            size += property.1.type_decl.size();
        }
        size
    }
    pub fn instantiate(&self,compiler:&mut PhiCCompiler<'a>,jit:&mut JITModule,context:&mut PhiCContext<'a>,builder:&mut FunctionBuilder,args:Vec<PhiCExpr<'a>>) -> Result<PhiCValue,PhiCError> {
        let size = builder.ins().iconst(I64,self.size() as i64);
        let ptr = call_phi_c_alloc(compiler,jit,builder,size);
        if self.properties.len()!=args.len(){
            return Err(PhiCError::new(PhiCErrorType::InvalidValue,String::from("x")))
        }
        let mut offset = 0;
        for (property,arg) in self.properties.iter().zip(args){
            let value = arg.compile_expr(compiler,jit,context,builder)?;
            PhiCTests::test_type_property(compiler,builder,property.1.type_decl.clone(),value.clone())?;
            builder.ins().store(MemFlags::new(),value.value,ptr,offset as i32);
            offset += value.type_decl.size()
        }
        Ok(PhiCValue::new(ptr,PhiCType::Object(self.name)))

    }
}