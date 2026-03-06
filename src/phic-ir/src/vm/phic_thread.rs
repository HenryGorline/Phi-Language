use cranelift::frontend::FunctionBuilder;
use cranelift::prelude::Block;
use cranelift_jit::JITModule;
use cranelift_module::Module;
use indexmap::IndexMap;
use crate::vm::func::phic_func_call::{PhiCIRFuncCall};
use crate::vm::phic_vm::PhiCVM;
use crate::vm::phic_vm_error::PhiCVMError;
use crate::{
    vm::{phic_segment::PhiCSegment},
};
use crate::vm::types::phic_type::PhiCIRType;
use crate::vm::mem::phic_var::{PhiCIRVar};
use crate::vm::mem::phic_stack::{PhiCStack};

pub struct PhiCThread<'a> {
    pub stack: PhiCStack,
    pub vars: Vec<IndexMap<String, PhiCIRVar>>,
    pub labels: IndexMap<String, Block>,
    pub return_types:Vec<PhiCIRType>,
    pub func_refs: IndexMap<String, PhiCIRFuncCall>,
    pub error_handler: Option<String>,
    pub builder: FunctionBuilder<'a>,
    pub segment: PhiCSegment,

    pub pc: usize,
}
impl <'a>PhiCThread<'a> {
    pub fn new(
        return_types: Vec<PhiCIRType>,
        builder: FunctionBuilder<'a>,
        segment: PhiCSegment,
    ) -> PhiCThread {
        PhiCThread {
            stack: PhiCStack::new(),
            vars: vec![IndexMap::new()],
            labels: IndexMap::new(),
            segment,
            return_types,
            func_refs: IndexMap::new(),
            error_handler: None,
            builder,
            pc: 0,
        }
    }
    pub fn get_or_create_label(&mut self, name:String) -> Block {
        if self.labels.contains_key(&name) {
            *self.labels.get(&name).unwrap()
        } else {
            let block = self.builder.create_block();
            self.labels.insert(name, block);
            block
        }

    }
    pub fn get_var(&self, name: String) -> Result<PhiCIRVar, PhiCVMError> {
        for var_map in self.vars.iter().rev() {
            if var_map.contains_key(&name) {
                return Ok(var_map.get(&name).unwrap().clone());
            }
        }
        Err(PhiCVMError::InvalidIdentifier(format!("Variable '{}' not found",name)))
    }
    pub fn get_var_mut(&mut self, name: String) -> Result<&mut PhiCIRVar, PhiCVMError> {
        for var_map in self.vars.iter_mut().rev() {
            if var_map.contains_key(&name) {
                return Ok(var_map.get_mut(&name).unwrap());
            }
        }
        Err(PhiCVMError::InvalidIdentifier(format!("Variable '{}' not found",name)))
    }
    pub fn get_func_call(
        &mut self,
        vm: &PhiCVM,
        jit:&mut JITModule,
        name: String,
    ) -> Result<PhiCIRFuncCall, PhiCVMError> {
        if let Some(cached_reference) = self.func_refs.get(&name) {
            Ok(cached_reference.clone())
        } else {
            let func = vm.peek_module()?.functions.get(&name).ok_or(PhiCVMError::InvalidIdentifier(format!("Function '{}' not found",name)))?;
            let id = vm.peek_module()?.function_ids.get(&name).ok_or(PhiCVMError::InvalidIdentifier(format!("Function '{}' not found",name)))?;
            let reference = jit.declare_func_in_func(*id, self.builder.func);
            let call = PhiCIRFuncCall::new(reference,func.parameters.clone(),func.return_types.clone());
            self.func_refs.insert(name, call.clone());
            Ok(call)
        }
    }
    pub fn compile(&mut self,vm:&PhiCVM,jit:&mut JITModule) -> Result<(), PhiCVMError> {
        while self.pc < self.segment.instructions.len() {
            let instruction = self.segment.instructions[self.pc].clone();
            println!("{:?}",instruction);
            let result = instruction.execute(vm,jit,self);
            match result {
                Ok(_) => {}
                Err(e) => {
                    if let Some(_) = self.error_handler {
                        
                    } else {
                        return Err(e);
                    }
                }
            }
            self.pc += 1;
        }
        Ok(())
    }
}
