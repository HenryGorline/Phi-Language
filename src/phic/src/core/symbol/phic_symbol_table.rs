use cranelift::frontend::FunctionBuilder;
use cranelift::prelude::{StackSlotData, StackSlotKind};
use indexmap::IndexMap;
use crate::core::ast::phic_parameter::PhiCParameter;
use crate::core::error::phic_error::{PhiCError, PhiCErrorType};
use crate::core::phic_compiler::PhiCCompiler;
use crate::core::symbol::phic_var::{PhiCVar, PhiCVarType};

pub struct PhiCSymbolTable<'a> {
    pub vars: Vec<IndexMap<&'a str, PhiCVar<'a>>>,
}
impl <'a> PhiCSymbolTable<'a>  {
    pub fn new() -> PhiCSymbolTable<'a>  {
        PhiCSymbolTable {
            vars: vec![IndexMap::new()]
        }
    }
    pub fn from_parameters(compiler: &mut PhiCCompiler,builder: &mut FunctionBuilder,parameters: Vec<PhiCParameter<'a>>) -> Result<PhiCSymbolTable<'a>, PhiCError> {
        let mut symbol_table = PhiCSymbolTable::new();
        for param in parameters {
            let slot = builder.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot,
                param.type_decl.size() as u32,
                1
            ));
            symbol_table.insert_var(&param.name, PhiCVar::new(param.type_decl, slot, PhiCVarType::Var(false)))?;
        }
        Ok(symbol_table)
    }
    pub fn next_scope(&mut self) {
        self.vars.push(IndexMap::new());
    }
    pub fn end_scope(&mut self){
        self.vars.pop().unwrap();
    }
    pub fn insert_var(&mut self,name:&'a str,var:PhiCVar<'a>) -> Result<(),PhiCError>{
        if self.has_var(name) {
            return Err(PhiCError::new(
                PhiCErrorType::UnknownIdentifier,
                format!("Variable '{}' already exists", name),
            ))
        }
        self.vars.last_mut().unwrap().insert(name.clone(),var);
        Ok(())
    }
    pub fn get_var(&self,name:&'a str) -> Result<&PhiCVar<'a>, PhiCError>{
        for vars in self.vars.iter().rev(){
            if vars.contains_key(name) {
                return Ok(vars.get(name).unwrap());
            }
        }
        Err(PhiCError::new(
            PhiCErrorType::UnknownIdentifier,
            format!("Variable '{}' not found", name),
        ))
    }
    pub fn get_var_mut(&mut self,name:&'a str) -> Result<&mut PhiCVar<'a>, PhiCError>{
        for vars in self.vars.iter_mut().rev(){
            if vars.contains_key(name) {
                return Ok(vars.get_mut(name).unwrap());
            }
        }
        Err(PhiCError::new(
            PhiCErrorType::UnknownIdentifier,
            format!("Variable '{}' not found", name),
        ))
    }
    pub fn has_var(&mut self,name:&'a str) -> bool{
        self.get_var(name).is_ok()
    }
    pub fn clear_var(&mut self,name:&'a str) -> Result<(), PhiCError>{
        for vars in self.vars.iter_mut().rev(){
            if vars.contains_key(name) {
                vars.shift_remove(name);
                return Ok(())
            }
        }
        Err(PhiCError::new(
            PhiCErrorType::UnknownIdentifier,
            format!("Variable '{}' not found", name),
        ))
    }
    pub fn merge(&mut self, other:PhiCSymbolTable<'a>) -> Result<(), PhiCError>{
        for (left,right) in self.vars.iter_mut().zip(other.vars.iter()) {
            for var in right{
                if left.contains_key(var.0) {
                    return Err(PhiCError::new(
                        PhiCErrorType::UnknownIdentifier,
                        format!("Variable '{}' already exists", var.0),
                    ))
                }
                left.insert(var.0.clone(),var.1.clone());

            }
        }
        Ok(())
    }

}
