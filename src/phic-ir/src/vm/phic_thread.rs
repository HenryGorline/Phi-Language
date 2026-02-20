use std::collections::HashMap;
use cranelift::frontend::FunctionBuilder;
use cranelift::prelude::Block;
use cranelift_jit::JITModule;
use cranelift_module::Module;
use crate::vm::ir::phic_func_call::{PhiCIRFuncCall};
use crate::vm::ir::phic_identifier::PhiCIdentifier;
use crate::vm::phic_vm::PhiCVM;
use crate::vm::phic_vm_error::PhiCVMError;
use crate::{
    types::phic_type::PhiCType,
    vm::{phic_segment::PhiCSegment},
};
use crate::vm::mem::phic_slot::{PhiCSlot};
use crate::types::phic_value::PhiCValue;

pub struct PhiCThread<'a> {
    pub stack: Vec<PhiCValue>,
    pub slots: HashMap<PhiCIdentifier<'a>, PhiCSlot>,
    pub labels: HashMap<PhiCIdentifier<'a>, Block>,
    pub type_decl: &'a [PhiCType],

    pub func_refs: HashMap<PhiCIdentifier<'a>, PhiCIRFuncCall<'a>>,
    pub builder: FunctionBuilder<'a>,
    pub segment: PhiCSegment<'a>,
    pub pc: usize,
}
impl<'a> PhiCThread<'a> {
    pub fn new(
        type_decl: &'a [PhiCType],
        builder: FunctionBuilder<'a>,
        segment: PhiCSegment<'a>,
    ) -> PhiCThread<'a> {
        PhiCThread {
            stack: Vec::new(),
            slots: HashMap::new(),
            labels: HashMap::new(),
            segment,
            type_decl,
            func_refs: HashMap::new(),
            builder,
            pc: 0,
        }
    }
    pub fn get_func_call(
        &mut self,
        vm: &PhiCVM<'a>,
        module: &mut JITModule,
        name: PhiCIdentifier<'a>,
    ) -> Result<PhiCIRFuncCall<'a>, PhiCVMError> {
        if let Some(cached_reference) = self.func_refs.get(&name) {
            Ok(*cached_reference)
        } else {
            let id = vm.function_ids.get(&name).ok_or(PhiCVMError::InvalidIdentifier)?;
            let return_types = vm.functions.get(&name).unwrap().return_types;
            let reference = module.declare_func_in_func(*id, self.builder.func);
            let call = PhiCIRFuncCall::new(reference,return_types);
            self.func_refs.insert(name, call);
            Ok(call)
        }
    }
    pub fn compile(&mut self,vm:&PhiCVM<'a>, module: &mut JITModule) -> Result<(), PhiCVMError> {
        while self.pc < self.segment.instructions.len() {
            let instruction = self.segment.instructions[self.pc].clone();
            instruction.execute(vm,module,self)?;
            self.pc += 1;
        }
        Ok(())
    }
}
