use std::fmt::format;
use cranelift_jit::JITModule;

use crate::expr::phi_expr::PhiExpr;
use crate::func::phi_func::PhiFuncType;
use crate::stmt::phi_block::PhiBlock;
use crate::stmt::phi_stmt::PhiStmt;
use crate::{
    compiler::phi_compiler::PhiCompiler, error::phi_error::PhiError, func::phi_func::PhiFunc,
    object::phi_class::PhiClass, sym::phi_parameter::PhiParameter, types::phi_type::PhiType,
};
use crate::func::phi_context::PhiContextType;
use crate::func::phi_property::PhiProperty;
use crate::types::phi_type::PhiType::Str;

#[derive(Clone, Debug)]
pub struct PhiImpl {
    pub props: Vec<PhiProperty>,
    pub funcs: Vec<PhiFunc>,
}
impl PhiImpl {
    pub fn new(props:Vec<PhiProperty>, funcs: Vec<PhiFunc>) -> Self {
        PhiImpl {
            props,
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
            PhiStmt::VarDecl(String::from("this"), PhiExpr::New(PhiType::Class(class.name.clone()))),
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
        for prop in &self.props {
            if let Some(getter) = prop.getter.clone(){
                let func = PhiFunc::new(format!("{}.{}.{}",class.name.clone(),prop.name.clone(),"Get"),vec![PhiParameter::new(String::from("this"),PhiType::Class(class.name.clone()),None)],prop.type_decl.clone(),getter,PhiFuncType::Default);
                compiler.declare_function(module, func,PhiContextType::Impl)?;
            }
            if let Some(setter) = prop.setter.clone(){
                let func = PhiFunc::new(format!("{}.{}.{}",class.name.clone(),prop.name.clone(),"Set"),vec![PhiParameter::new(String::from("this"),PhiType::Class(class.name.clone()),None),PhiParameter::new(String::from("value"),prop.type_decl.clone(),None)],PhiType::Void,setter,PhiFuncType::Default);
                compiler.declare_function(module, func,PhiContextType::Impl)?;
            }
        }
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
