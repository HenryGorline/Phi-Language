use crate::compiler::phi_compiler::PhiCompiler;
use crate::error::phi_error::{PhiError, PhiErrorType};
use crate::sym::phi_parameter::PhiParameter;
use crate::types::pointer_data::AddressType;
use crate::sym::phi_var::PhiVar;
use crate::types::phi_type::{PhiType};
use cranelift::frontend::FunctionBuilder;
use cranelift::prelude::types::I64;
use cranelift::prelude::{InstBuilder, StackSlotData, StackSlotKind};
use cranelift_jit::JITModule;use indexmap::IndexMap;
use crate::compiler::phi_runtime::call_phi_release;

#[derive(Debug,Clone)]
pub struct PhiSymbolTable {
    pub vars: Vec<IndexMap<String, PhiVar>>,
}
impl  PhiSymbolTable {

    pub fn new() -> PhiSymbolTable {
        PhiSymbolTable {
            vars: vec![IndexMap::new()]
        }
    }
    pub fn from_parameters(compiler: &mut PhiCompiler,builder: &mut FunctionBuilder,parameters: Vec<PhiParameter>) -> Result<PhiSymbolTable, PhiError> {
        let mut symbol_table = PhiSymbolTable::new();
        for param in parameters {
            let slot = builder.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot,
                param.type_.size(compiler)?,
                1
            ));
            symbol_table.insert_var(&param.name, PhiVar::new(param.type_, slot, false));
        }
        Ok( symbol_table)
    }
    pub fn new_scope(&mut self) {
        self.vars.push(IndexMap::new());
    }
    pub fn end_scope(
        &mut self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        builder: &mut FunctionBuilder,
    ) -> Result<(), PhiError> {
        let scope = self.vars.pop().unwrap();
        for var in scope {
            match &var.1.type_decl {
                PhiType::Ptr(_) => {
                    let addr = builder.ins().stack_load(I64, var.1.slot, 0);
                    call_phi_release(compiler, module, builder, addr);
                }
                _ => {}
            }
        }
        Ok(())
    }
    pub fn insert_var(&mut self, name: &str, var: PhiVar) {
        self.vars.last_mut().unwrap().insert(name.to_string(), var);
    }
    pub fn has_var(&self, name: &str) -> bool { self.get_var(name).is_ok() }
    pub fn get_var(&self, name: &str) -> Result<&PhiVar, PhiError> {
        for var_map in self.vars.iter().rev() {
            if var_map.contains_key(name) {
                return Ok(var_map.get(name).unwrap());
            }
        }
        Err(PhiError::new(
            format!("Variable '{}' not found", name),
            PhiErrorType::InvalidIdentifier,
        ))
    }
    pub fn remove_var(&mut self, name: &str) -> Result<PhiVar, PhiError> {
        for var_map in self.vars.iter_mut().rev() {
            if var_map.contains_key(name) {
                return Ok(var_map.shift_remove(name).unwrap());
            }
        }
        Err(PhiError::new(
            format!("Variable '{}' not found", name),
            PhiErrorType::InvalidIdentifier,
        ))
    }
    pub fn get_var_mut(&mut self, name: &str) -> Result<&mut PhiVar, PhiError> {
        for var_map in self.vars.iter_mut().rev() {
            if var_map.contains_key(name) {
                return Ok(var_map.get_mut(name).unwrap());
            }
        }
        Err(PhiError::new(
            format!("Variable '{}' not found", name),
            PhiErrorType::InvalidIdentifier,
        ))
    }
    pub fn merge(&mut self, other: PhiSymbolTable) -> PhiSymbolTable{
        let mut symbols = self.clone();
        symbols.vars.extend(other.vars);
        symbols
    }
}
