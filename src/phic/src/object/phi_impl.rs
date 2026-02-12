use std::fmt::format;
use cranelift_jit::JITModule;use nom::bytes::complete::tag;
use nom::character::complete::multispace1;
use nom::combinator::map;
use nom::IResult;
use nom::sequence::tuple;
use crate::expr::phi_expr::PhiExpr;
use crate::func::phi_func::PhiFuncType;
use crate::stmt::phi_block::PhiBlock;
use crate::stmt::phi_stmt::PhiStmt;
use crate::{
    compiler::phi_compiler::PhiCompiler, error::phi_error::PhiError, func::phi_func::PhiFunc,
    object::phi_class::PhiClass, sym::phi_parameter::PhiParameter, types::phi_type::PhiType,
};
use crate::func::phi_context::PhiContextType;

#[derive(Clone, Debug)]
pub struct PhiImpl {
    pub funcs: Vec<PhiFunc>,
}
impl PhiImpl {
    pub fn new(funcs: Vec<PhiFunc>) -> Self {
        PhiImpl {
            funcs
        }
    }
    pub fn setup(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        class: PhiClass,
    ) -> Result<(), PhiError> {
        let mut block = PhiBlock::new(vec![
            PhiStmt::VarDecl(String::from("this"), PhiExpr::NewUninit(PhiType::Class(class.name.clone()))),
        ]);
        for param in &class.properties {
            block.statements.push(PhiStmt::PropertyAssign(
                String::from("this"),
                param.name.clone(),
                PhiExpr::Qualifier(param.name.clone()),
            ));
        }
        block.statements.push(PhiStmt::Return(Some(PhiExpr::Qualifier(String::from("this")))));
        let constructor  = PhiFunc::new(
            class.name.clone(),
            class.properties.clone(),
            PhiType::Class(class.name.clone()),
            block,
            PhiFuncType::Default,
        );
        compiler.declare_function(module, constructor,PhiContextType::Global)?;
        for func in &self.funcs {
            let mut func = func.clone();
            let mut parameters = vec![];
            parameters.push(PhiParameter::new(
                String::from("this"),
                PhiType::Class(class.name.clone()),
                None,
            ));
            parameters.extend(func.parameters.clone());
            func.parameters = parameters;
            func.name = format!("{}.{}", class.name, func.name);
            compiler.declare_function(module, func,PhiContextType::Impl)?;
        }

        Ok(())
    }
}
