use std::collections::HashMap;
use cranelift::frontend::FunctionBuilder;
use cranelift::prelude::Block;
use cranelift_jit::JITModule;
use cranelift_module::Module;
use crate::vm::ir::phic_func_call::{PhiCIRFuncCall};
use crate::vm::phic_vm::PhiCVM;
use crate::vm::phic_vm_error::PhiCVMError;
use crate::{
    vm::{phic_segment::PhiCSegment},
};
use crate::vm::types::phic_type_decl::PhiCIRType;
use crate::vm::mem::phic_slot::{PhiCSlot};
use crate::vm::mem::phic_register::{PhiCStack};

pub struct PhiCThread<'a> {
    pub stack: PhiCStack,
    pub slots: HashMap<&'a str, PhiCSlot>,
    pub labels: HashMap<&'a str, Block>,
    pub return_types:Vec<PhiCIRType>,

    pub func_refs: HashMap<&'a str, PhiCIRFuncCall>,
    pub builder: FunctionBuilder<'a>,
    pub segment: PhiCSegment<'a>,
    pub pc: usize,
}
impl<'a> PhiCThread<'a> {
    pub fn new(
        return_types: Vec<PhiCIRType>,
        builder: FunctionBuilder<'a>,
        segment: PhiCSegment<'a>,
    ) -> PhiCThread<'a> {
        PhiCThread {
            stack: PhiCStack::new(),
            slots: HashMap::new(),
            labels: HashMap::new(),
            segment,
            return_types,
            func_refs: HashMap::new(),
            builder,
            pc: 0,
        }
    }
    pub fn get_func_call(
        &mut self,
        vm: &PhiCVM,
        module: &mut JITModule,
        name: &'a str,
    ) -> Result<PhiCIRFuncCall, PhiCVMError> {
        if let Some(cached_reference) = self.func_refs.get(&name) {
            Ok(cached_reference.clone())
        } else {
            let id = vm.function_ids.get(&name).ok_or(PhiCVMError::InvalidIdentifier)?;
            let return_types = vm.functions.get(&name).unwrap().return_types.clone();
            let reference = module.declare_func_in_func(*id, self.builder.func);
            let call = PhiCIRFuncCall::new(reference,return_types);
            self.func_refs.insert(name, call.clone());
            Ok(call)
        }
    }
    pub fn compile(&mut self,vm:&PhiCVM, module: &mut JITModule) -> Result<(), PhiCVMError> {
        while self.pc < self.segment.instructions.len() {
            let instruction = self.segment.instructions[self.pc].clone();
            instruction.execute(vm,module,self)?;
            self.pc += 1;
        }
        Ok(())
    }
}
