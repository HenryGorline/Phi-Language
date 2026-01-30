use crate::compiler::phi_compiler::PhiCompiler;
use crate::error::phi_error::PhiError;
use crate::stmt::phi_block::PhiBlock;
use crate::sym::phi_parameter::PhiParameter;
use crate::types::phi_type::PhiType;
use crate::types::phi_type_parameter::{PhiTypeParameter, pass_generic};
use cranelift_jit::JITModule;
use cranelift_module::FuncId;
use indexmap::IndexMap;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiFunc {
    pub name: String,

    pub type_parameters: Vec<PhiTypeParameter>,
    pub parameters: Vec<PhiParameter>,
    pub return_type: PhiType,
    pub block: PhiBlock,
    pub func_type: PhiFuncType,
    pub id: Option<FuncId>,
}
impl PhiFunc {
    pub fn new(
        name: String,
        type_parameters: Vec<PhiTypeParameter>,
        parameters: Vec<PhiParameter>,
        return_type: PhiType,
        block: PhiBlock,
        func_type: PhiFuncType,
    ) -> PhiFunc {
        PhiFunc {
            name,
            type_parameters,
            parameters,
            return_type,
            block,
            func_type,
            id: None,
        }
    }
    pub fn pass_generics(
        &self,
        compiler: &mut PhiCompiler,
        jit: &mut JITModule,
        type_args: Vec<PhiType>,
    ) -> Result<PhiFunc, PhiError> {
        if type_args.len() == 0 {
            return Ok(self.clone());
        }
        let mut generics = IndexMap::new();
        for (index, type_parameter) in self.type_parameters.iter().enumerate() {
            generics.insert(type_parameter.name.clone(), type_args[index].clone());
        }
        let mut func = self.clone();
        func.name = format!(
            "{}<{}>",
            self.name,
            type_args
                .iter()
                .map(|x| x.to_string())
                .collect::<Vec<String>>()
                .join(",")
        );
        for statement in func.block.statements.iter_mut() {
            statement.pass_generics(compiler, jit, generics.clone());
        }
        for parameter in func.parameters.iter_mut() {
            pass_generic(&mut parameter.type_, generics.clone());
        }
        pass_generic(&mut func.return_type, generics.clone());
        let func = compiler.declare_function(jit, func.clone())?;
        Ok(func)
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum PhiFuncType {
    Default,
    Virtual,
    Abstract,
}
