use cranelift_jit::JITModule;
use crate::compiler::phi_compiler::PhiCompiler;
use crate::sym::phi_parameter::PhiParameter;
use crate::error::phi_error::{PhiError};
use crate::func::phi_func::{PhiFunc};
use crate::stmt::phi_block::PhiBlock;
use crate::stmt::phi_stmt::PhiStmt;
use crate::types::phi_type::PhiType;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiImpl {
    pub functions: Vec<PhiFunc>,
}
impl PhiImpl {
    pub fn new(functions: Vec<PhiFunc>) -> PhiImpl {
        PhiImpl { functions }
    }
    pub fn setup(&mut self, compiler: &mut PhiCompiler,module: &mut JITModule,name: String) -> Result<(), PhiError> {
        for function in self.functions.iter() {
            let mut function = function.clone();
            let mut new_parameters = vec![PhiParameter::new(
                String::from("this"),
                PhiType::Custom(name.clone(),vec![]),
                None,
                false,
            )];
            new_parameters.extend(function.parameters.clone());
            let function_name = format!("{}_{}", name, function.name);
            function.name = function_name.clone();
            compiler.declare_function(module,PhiFunc::new(
                function_name,
                function.type_parameters,
                new_parameters,
                function.return_type,
                function.block,
                function.func_type,
            ))?;
        }
        Ok(())
    }

}
pub fn is_mutable(function:PhiBlock,target_name:String)  -> bool{
    for stmt in function.statements.iter() {
        match stmt{
            PhiStmt::Assign(name,_)=>{
                return *name == target_name.clone();
            }
            PhiStmt::PropertyAssign(name,_,_) =>{
                return *name == target_name.clone()
            }
            PhiStmt::If(branches,else_) => {
                for branch in branches.iter() {
                    if is_mutable(branch.1.clone(),target_name.clone()){
                        return true;
                    }
                }
                if let Some(else_) = else_ {
                    return is_mutable(else_.clone(),target_name.clone());
                }
            }
            PhiStmt::For(_,loop_block)=>{
                return is_mutable(loop_block.clone(),target_name.clone());
            }
            PhiStmt::ForIndex(_,_,loop_block)=>{
                return is_mutable(loop_block.clone(),target_name.clone());
            }
            PhiStmt::Then(then) =>{
                return is_mutable(then.clone(),target_name.clone());
            }
            PhiStmt::Match(_,matches) =>{
                for match_ in matches.iter() {
                    if is_mutable(match_.2.clone(),target_name.clone()){
                        return true;
                    }
                }
            }
            _ =>{

            }
        }
    }
    false
}