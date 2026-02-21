use crate::types::phic_type::PhiCType;
use crate::types::phic_value::PhiCValue;
use crate::vm::phic_thread::PhiCThread;
use crate::vm::phic_vm_error::PhiCVMError;
use cranelift::prelude::types::I64;
use cranelift::prelude::{FunctionBuilder, InstBuilder, StackSlotData, StackSlotKind};
use cranelift::codegen::ir::StackSlot;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCSlot {
    pub slot: StackSlot,
    pub types: Vec<PhiCType>,
    pub capacity: usize,
    pub size: usize,
}
impl PhiCSlot {
    pub fn new(capacity: usize,thread: &mut PhiCThread) -> Result<PhiCSlot, PhiCVMError> {
        let slot = thread.builder.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, capacity as u32, 1));
        Ok(PhiCSlot {
            slot,
            types: Vec::new(),
            capacity,
            size: 0,
        })
    }
    pub fn push(&mut self, builder: &mut FunctionBuilder, value: PhiCValue) -> Result<(), PhiCVMError> {
        if self.size + value.type_decl.size() > self.capacity {
            return Err(PhiCVMError::Overflow);
        }
        builder.ins().stack_store(value.value, self.slot, self.size as i32);
        self.types.push(value.type_decl);
        self.size += value.type_decl.size();
        Ok(())
    }
    pub fn pop(&mut self,builder: &mut FunctionBuilder) -> Result<PhiCValue, PhiCVMError> {
        if self.size == 0 {
            return Err(PhiCVMError::Underflow);
        }
        let type_decl = self.types.pop().ok_or(PhiCVMError::Underflow)?;
        let load = builder.ins().stack_load(I64, self.slot, (self.size - type_decl.size()) as i32);
        self.size -= type_decl.size();
        Ok(PhiCValue::new(type_decl, load))
    }
    pub fn values(&self,builder: &mut FunctionBuilder) -> Vec<PhiCValue> {
        let mut values = Vec::new();
        for i in 0..self.types.len() {
            let offset = self.types[i as usize].size() * i;
            let load = builder.ins().stack_load(I64, self.slot, offset as i32);
            values.push(PhiCValue::new(self.types[i as usize], load));
        }
        values
    }
    pub fn clear(&mut self){
        self.types.clear();
        self.size = 0;
    }
}
