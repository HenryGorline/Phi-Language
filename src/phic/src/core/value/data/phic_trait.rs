use crate::core::ast::phic_expr::PhiCExpr;
use crate::core::error::phic_error::{PhiCError, PhiCErrorType};
use crate::core::function::phic_context::PhiCContext;
use crate::core::function::phic_function::PhiCFunction;
use crate::core::phic_compiler::PhiCCompiler;
use crate::core::phic_runtime::call_phi_c_alloc;
use crate::core::phic_tests::PhiCTests;
use crate::core::value::data::phic_data_structure::PhiCDataStructure;
use crate::core::value::phic_type::PhiCType;
use crate::core::value::phic_value::PhiCValue;
use cranelift::frontend::FunctionBuilder;
use cranelift::prelude::types::I64;
use cranelift::prelude::{InstBuilder, MemFlags};
use cranelift_jit::JITModule;
use indexmap::IndexMap;
use crate::core::ast::phic_parameter::PhiCParameter;

#[derive(Clone, Debug)]
pub struct PhiCTrait<'a> {
    pub name: &'a str,
    pub methods: IndexMap<&'a str, (Vec<PhiCParameter<'a>>,Option<PhiCType<'a>>)>,
}

impl <'a> PhiCTrait<'a> {
    pub fn new(name:&'a str,methods:IndexMap<&'a str, (Vec<PhiCParameter<'a>>,Option<PhiCType<'a>>)>) -> PhiCTrait<'a> {
        PhiCTrait{
            name,
            methods
        }
    }
}