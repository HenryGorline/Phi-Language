use cranelift::frontend::FunctionBuilder;
use cranelift::prelude::{InstBuilder, MemFlags, StackSlotData, StackSlotKind};
use cranelift::prelude::types::{I64, I8};
use cranelift_jit::JITModule;
use indexmap::IndexMap;
use crate::core::ast::phic_expr::PhiCExpr;
use crate::core::error::phic_error::{PhiCError, PhiCErrorType};
use crate::core::function::phic_context::PhiCContext;
use crate::core::phic_compiler::PhiCCompiler;
use crate::core::phic_runtime::call_phi_c_alloc;
use crate::core::phic_tests::PhiCTests;
use crate::core::value::object::phic_data_structure::PhiCDataStructure;
use crate::core::value::phic_type::PhiCType;
use crate::core::value::phic_value::PhiCValue;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCField<'a> {
    pub name: &'a str,
    pub variants: IndexMap<&'a str, PhiCType<'a>>,
}
impl <'a> PhiCField<'a> {
    pub fn new(name:&'a str,variants:IndexMap<&'a str, PhiCType<'a>>) -> PhiCField<'a> {
        PhiCField{
            name,
            variants
        }
    }
}
impl<'a> PhiCDataStructure<'a> for PhiCField<'a> {
    fn size(&self) -> usize {
        self.variants.values().map(|x|x.size()).max().unwrap()
    }

    fn find(&self, name: &'a str) -> Result<(PhiCType<'a>, usize), PhiCError> {
        for (index, variant) in self.variants.iter().enumerate() {
            if **variant.0 == *name {
                return Ok((variant.1.clone(),index));
            }
        }
        Err(PhiCTests::err_unknown_property(name,self.name))
    }

    fn instantiate(&self, compiler: &mut PhiCCompiler<'a>, jit: &mut JITModule, context: &mut PhiCContext<'a>, builder: &mut FunctionBuilder, args: Vec<PhiCExpr<'a>>) -> Result<PhiCValue<'a>, PhiCError> {
        if args.len() != 1 {
            return Err(PhiCError::new(PhiCErrorType::UnknownIdentifier,String::from("Enum instantiation require exactly one argument")))
        }
        let arg = args[0].clone();
        let value = arg.compile_expr(compiler,jit,context,builder)?;
        let mut tag = 0;
        for property in self.variants.clone(){
            if property.1.is(compiler,builder,value.type_decl.clone()){
                let size = builder.ins().iconst(I64,property.1.size() as i64);
                let ptr = call_phi_c_alloc(compiler,jit,builder,size);
                builder.ins().store(MemFlags::new(),value.value,ptr,0);
                let slot = builder.create_sized_stack_slot(StackSlotData::new(
                    StackSlotKind::ExplicitSlot,
                    9,
                    0
                ));
                builder.ins().stack_store(ptr,slot,0);
                let tag = builder.ins().iconst(I8,tag as i64);
                builder.ins().stack_store(tag,slot,8);
                let addr = builder.ins().stack_addr(I64,slot,0);
                return Ok(PhiCValue::new(addr,PhiCType::Field(self.name)))
            }
            else{
                tag += 1;
            }
        }
        Err(PhiCError::new(PhiCErrorType::InvalidValue,String::from("a")))

    }
}