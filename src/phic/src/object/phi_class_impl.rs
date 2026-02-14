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
use crate::func::phi_constructor::PhiConstructor;
use crate::func::phi_context::PhiContextType;
use crate::types::phi_type::PhiType::Str;

#[derive(Clone, Debug)]
pub struct PhiClassImpl {
    pub constructors: Vec<PhiConstructor>,
    pub funcs: Vec<PhiFunc>,
}
impl PhiClassImpl {
    pub fn new(constructors:Vec<PhiConstructor>,funcs: Vec<PhiFunc>) -> Self {
        PhiClassImpl {
            constructors,
            funcs
        }
    }
    pub fn setup(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        class: PhiClass,
    ) -> Result<(), PhiError> {
        for constructor in &self.constructors {
            let mut block = PhiBlock::new(vec![]);
            block.statements.push(PhiStmt::VarDecl(String::from("this"),PhiExpr::Initialize(class.name.clone(),vec![])));
            block.statements.extend(constructor.block.statements.clone());
            block.statements.push(PhiStmt::Return(Some(PhiExpr::Qualifier(String::from("this")))));
            let mut func = PhiFunc::new(format!("{}.New_{}",class.name.clone(),constructor.parameters.iter().map(|param|param.type_.to_string()).collect::<Vec<_>>().join("_")),constructor.parameters.clone(),PhiType::Class(class.name.clone()),block,PhiFuncType::Default);
            compiler.declare_function(module,&mut func,PhiContextType::Global)?;
        }
        for func in &self.funcs {
            let mut func = func.clone();
            let mut parameters = vec![];
            parameters.push(PhiParameter::new(
                String::from("this"),
                PhiType::Class(class.name.clone()),
                true,
                None,
            ));
            parameters.extend(func.parameters.clone());
            func.parameters = parameters;
            func.name = format!("{}.{}", class.name, func.name);
            compiler.declare_function(module, &mut func,PhiContextType::Impl)?;
        }

        Ok(())
    }
}
