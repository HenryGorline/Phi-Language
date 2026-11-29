use cranelift::frontend::FunctionBuilder;
use cranelift::prelude::{InstBuilder, MemFlags};
use cranelift::prelude::types::I64;
use cranelift_jit::JITModule;
use indexmap::IndexMap;
use crate::core::ast::phic_expr::PhiCExpr;
use crate::core::error::phic_error::{PhiCError, PhiCErrorType};
use crate::core::function::phic_context::PhiCContext;
use crate::core::function::phic_function::PhiCFunction;
use crate::core::function::phic_method::PhiCMethod;
use crate::core::phic_compiler::PhiCCompiler;
use crate::core::phic_runtime::call_phi_c_alloc;
use crate::core::phic_tests::PhiCTests;
use crate::core::value::object::phic_data_structure::PhiCDataStructure;
use crate::core::value::phic_type::PhiCType;
use crate::core::value::phic_value::PhiCValue;

#[derive(Clone, Debug)]
pub struct PhiCClass<'a> {
    pub name: &'a str,
    pub properties: IndexMap<&'a str, PhiCType<'a>>,
    pub methods: IndexMap<&'a str, PhiCFunction<'a>>,
}

impl <'a> PhiCClass<'a> {
    pub fn new(name:&'a str,properties:IndexMap<&'a str, PhiCType<'a>>) -> PhiCClass<'a> {
        PhiCClass{
            name,
            properties,
            methods:IndexMap::new()
        }
    }
}
impl <'a> PhiCDataStructure<'a> for PhiCClass<'a>{
    fn size(&self) -> usize {
        self.properties.values().map(|x|x.size()).sum::<usize>()
    }

    fn find(&self, name: &'a str) -> Result<(PhiCType<'a>,usize), PhiCError> {
        let mut offset = 0;
        for property in self.properties.iter(){
            if *property.0 == name{
                return Ok((property.1.clone(),offset));
            }
            else {
                offset += property.1.size();
            }
        }
        Err(PhiCTests::err_unknown_property(name,self.name))
    }

    fn instantiate(&self, compiler: &mut PhiCCompiler<'a>, jit: &mut JITModule, context: &mut PhiCContext<'a>, builder: &mut FunctionBuilder, args: Vec<PhiCExpr<'a>>) -> Result<PhiCValue<'a>, PhiCError> {
        let size = builder.ins().iconst(I64,self.size() as i64);
        let ptr = call_phi_c_alloc(compiler,jit,builder,size);
        if self.properties.len()!=args.len(){
            return Err(PhiCError::new(PhiCErrorType::InvalidValue,String::from("x")))
        }
        let mut offset = 0;
        for (property,arg) in self.properties.iter().zip(args){
            let value = arg.compile_expr(compiler,jit,context,builder)?;
            PhiCTests::test_type_property(compiler,builder,property.1.clone(),value.clone())?;
            builder.ins().store(MemFlags::new(),value.value,ptr,offset as i32);
            offset += value.type_decl.size()
        }
        Ok(PhiCValue::new(ptr,PhiCType::Class(self.name)))
    }
}