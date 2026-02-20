use crate::types::phic_type::PhiCType;
use crate::types::phic_value::PhiCValue;
use crate::vm::ir::phic_identifier::PhiCIdentifier;
use crate::vm::phic_thread::PhiCThread;
use crate::vm::phic_vm::PhiCVM;
use crate::vm::phic_vm_error::PhiCVMError;
use cranelift::prelude::types::{I8, I16, I32, I64};
use cranelift::prelude::{InstBuilder, TrapCode};
use cranelift_jit::JITModule;
use crate::vm::mem::phic_mem_type::PhiCMemType;
use crate::vm::mem::phic_slot::PhiCSlot;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PhiCInstruction<'a> {
    Slot(PhiCIdentifier<'a>, usize),

    LoadBool(bool),
    LoadChar(char),
    LoadFloat32(f32),
    LoadFloat64(f64),
    LoadInt8(i64),
    LoadInt16(i64),
    LoadInt32(i64),
    LoadInt64(i64),

    Mov(PhiCMemType<'a>,PhiCMemType<'a>),
    Count(PhiCIdentifier<'a>, PhiCMemType<'a>),
    Copy(PhiCIdentifier<'a>, PhiCIdentifier<'a>),
    Swap(PhiCIdentifier<'a>, PhiCIdentifier<'a>),
    Pop(PhiCMemType<'a>),

    Return(PhiCMemType<'a>),
    Label(PhiCIdentifier<'a>),
    Jump(PhiCIdentifier<'a>),
    Branch(PhiCIdentifier<'a>, PhiCIdentifier<'a>, PhiCIdentifier<'a>),
    Exit,
    Call(PhiCIdentifier<'a>, PhiCIdentifier<'a>, PhiCIdentifier<'a>),

    Add(PhiCIdentifier<'a>, PhiCIdentifier<'a>),
    Sub(PhiCIdentifier<'a>, PhiCIdentifier<'a>),
    Mul(PhiCIdentifier<'a>, PhiCIdentifier<'a>),
    Div(PhiCIdentifier<'a>, PhiCIdentifier<'a>),
    Rem(PhiCIdentifier<'a>, PhiCIdentifier<'a>),
    Min(PhiCIdentifier<'a>, PhiCIdentifier<'a>),
    Max(PhiCIdentifier<'a>, PhiCIdentifier<'a>),

    
}
impl<'a> PhiCInstruction<'a> {
    pub fn execute(
        &self,
        vm: &PhiCVM<'a>,
        module: &mut JITModule,
        thread: &mut PhiCThread<'a>,
    ) -> Result<(), PhiCVMError> {
        match self {
            PhiCInstruction::Slot(name, size) => {
                let register = PhiCSlot::new(*size, thread)?;
                thread.slots.insert(*name, register);
            }
            PhiCInstruction::LoadBool(b) => {
                let value = thread.builder.ins().iconst(I8, *b as i64);
                thread.stack.push(PhiCValue::new(PhiCType::Bool, value));
            }
            PhiCInstruction::LoadChar(c) => {
                let value = thread.builder.ins().iconst(I16, *c as i64);
                thread.stack.push(PhiCValue::new(PhiCType::Char, value));
            }
            PhiCInstruction::LoadFloat32(f) => {
                let value = thread.builder.ins().f32const(*f);
                thread.stack.push(PhiCValue::new(PhiCType::Float32, value));
            }
            PhiCInstruction::LoadFloat64(f) => {
                let value = thread.builder.ins().f64const(*f);
                thread.stack.push(PhiCValue::new(PhiCType::Float64, value));
            }
            PhiCInstruction::LoadInt8(i) => {
                let value = thread.builder.ins().iconst(I8, *i);
                thread.stack.push(PhiCValue::new(PhiCType::Int8, value));
            }
            PhiCInstruction::LoadInt16(i) => {
                let value = thread.builder.ins().iconst(I16, *i);
                thread.stack.push(PhiCValue::new(PhiCType::Int16, value));
            }
            PhiCInstruction::LoadInt32(i) => {
                let value = thread.builder.ins().iconst(I32, *i);
                thread.stack.push(PhiCValue::new(PhiCType::Int32, value));
            }
            PhiCInstruction::LoadInt64(i) => {
                let value = thread.builder.ins().iconst(I64, *i);
                thread.stack.push(PhiCValue::new(PhiCType::Int64, value));
            }
            PhiCInstruction::Mov(input,output) => {
                match (input,output) {
                    (PhiCMemType::Slot(from),PhiCMemType::Slot(to)) => {
                        let from = thread.slots.get_mut(from).ok_or(PhiCVMError::InvalidIdentifier)?;
                        let value = from.pop(&mut thread.builder)?;
                        let to = thread.slots.get_mut(to).ok_or(PhiCVMError::InvalidIdentifier)?;
                        to.push(&mut thread.builder, value)?
                    }
                    (PhiCMemType::Stack,PhiCMemType::Slot(to)) => {
                        let value = thread.stack.pop().ok_or(PhiCVMError::Underflow)?;
                        let to = thread.slots.get_mut(to).ok_or(PhiCVMError::InvalidIdentifier)?;
                        to.push(&mut thread.builder, value)?
                    }
                    (PhiCMemType::Slot(from),PhiCMemType::Stack) => {
                        let from = thread.slots.get_mut(from).ok_or(PhiCVMError::InvalidIdentifier)?; 
                        let value = from.pop(&mut thread.builder)?; 
                        thread.stack.push(value)
                    }
                    _ => {
                        return Err(PhiCVMError::InvalidInstruction)
                    }
                }
            }
            PhiCInstruction::Count(from, to) => {
                let from = thread.slots.get(from).unwrap();
                let value = thread.builder.ins().iconst(I64, from.types.len() as i64);
                match to {
                    PhiCMemType::Slot(to) => {
                        let to = thread.slots.get_mut(to).ok_or(PhiCVMError::InvalidIdentifier)?; 
                        to.push(&mut thread.builder, PhiCValue::new(PhiCType::Int64, value))?
                    }
                    PhiCMemType::Stack => {
                        thread.stack.push(PhiCValue::new(PhiCType::Int64, value))
                    }
                }
            }
            PhiCInstruction::Copy(from, to) => {
                let from = thread
                    .slots
                    .get(from)
                    .ok_or(PhiCVMError::InvalidIdentifier)?
                    .clone();
                let to = thread
                    .slots
                    .get_mut(to)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let mut offset = 0;
                for type_decl in from.types.clone() {
                    let value = thread
                        .builder
                        .ins()
                        .stack_load(type_decl.raw(), from.slot, offset);
                    offset += type_decl.size() as i32;
                    to.push(&mut thread.builder, PhiCValue::new(type_decl, value))?;
                }
            }
            PhiCInstruction::Swap(from, to) => {
                if from == to {
                    return Ok(());
                }
                let temp_reg = thread
                    .slots
                    .remove(from)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let to_reg = thread
                    .slots
                    .remove(to)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                thread.slots.insert(*from, to_reg);
                thread.slots.insert(*to, temp_reg);
            }
            PhiCInstruction::Pop(mem) => {
                match mem {
                    PhiCMemType::Slot(name) => {
                        let register = thread
                            .slots
                            .get_mut(name)
                            .ok_or(PhiCVMError::InvalidIdentifier)?;
                        register.pop(&mut thread.builder)?;
                    } 
                    PhiCMemType::Stack => {
                        thread.stack.pop().ok_or(PhiCVMError::Underflow)?; 
                    }
                }
            }
            PhiCInstruction::Return(mem) => {
                match mem {
                    PhiCMemType::Slot(slot) => {
                        let register = thread
                            .slots
                            .get_mut(slot)
                            .ok_or(PhiCVMError::InvalidIdentifier)?;
                        let values = register.values(&mut thread.builder);
                        thread.builder.ins().return_(values.iter().map(|v| v.value).collect::<Vec<_>>().as_slice());
                    }
                    PhiCMemType::Stack => {
                        thread.builder.ins().return_(thread.stack.iter().map(|v| v.value).collect::<Vec<_>>().as_slice());
                    }
                }
            }
            PhiCInstruction::Label(name) => {
                let block = thread.builder.create_block();
                thread.labels.insert(*name, block);
                thread.builder.switch_to_block(block);
            }
            PhiCInstruction::Jump(name) => {
                let block = thread.labels.get(name).unwrap();
                thread.builder.ins().jump(*block, &[]);
            }
            PhiCInstruction::Branch(reg, then, else_) => {
                let then_block = thread.labels.get(then).unwrap();
                let else_block = thread.labels.get(else_).unwrap();
                let register = thread
                    .slots
                    .get_mut(reg)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let value = register.pop(&mut thread.builder)?;
                thread
                    .builder
                    .ins()
                    .brif(value.value, *then_block, &[], *else_block, &[]);
            }
            PhiCInstruction::Exit => {
                thread.builder.ins().trap(TrapCode::unwrap_user(1));
            }
            PhiCInstruction::Call(name, from, to) => {
                let reference = thread.get_func_call(vm, module, *name)?;
                let from = thread
                    .slots
                    .get(from)
                    .ok_or(PhiCVMError::InvalidIdentifier)?
                    .clone();
                let to = thread
                    .slots
                    .get_mut(to)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let mut values = vec![];
                let mut offset = 0;
                for type_decl in from.types.clone() {
                    let value = thread
                        .builder
                        .ins()
                        .stack_load(type_decl.raw(), from.slot, offset);
                    offset += type_decl.size() as i32;
                    values.push(value);
                }
                let call = thread.builder.ins().call(reference.func_ref, &values);
                let results = thread.builder.inst_results(call).to_vec();
                for (type_decl, value) in reference.return_types.iter().zip(results.iter()) {
                    to.push(&mut thread.builder, PhiCValue::new(*type_decl, *value))?;
                }
            }
            PhiCInstruction::Add(from, to) => {
                let from = thread
                    .slots
                    .get_mut(from)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let right = from.pop(&mut thread.builder)?;
                let left = from.pop(&mut thread.builder)?;
                let to = thread
                    .slots
                    .get_mut(to)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                match (left.type_decl, right.type_decl) {
                    (
                        PhiCType::Float32 | PhiCType::Float64,
                        PhiCType::Float32 | PhiCType::Float64,
                    ) => {
                        let value = thread.builder.ins().fadd(left.value, right.value);
                        to.push(&mut thread.builder, PhiCValue::new(left.type_decl, value))?;
                    }
                    (
                        PhiCType::Int8 | PhiCType::Int16 | PhiCType::Int32 | PhiCType::Int64,
                        PhiCType::Int8 | PhiCType::Int16 | PhiCType::Int32 | PhiCType::Int64,
                    ) => {
                        let value = thread.builder.ins().iadd(left.value, right.value);
                        to.push(&mut thread.builder, PhiCValue::new(left.type_decl, value))?;
                    }
                    _ => {}
                }
            }
            PhiCInstruction::Sub(from, to) => {
                let from = thread
                    .slots
                    .get_mut(from)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let right = from.pop(&mut thread.builder)?;
                let left = from.pop(&mut thread.builder)?;
                let to = thread
                    .slots
                    .get_mut(to)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                match (left.type_decl, right.type_decl) {
                    (
                        PhiCType::Float32 | PhiCType::Float64,
                        PhiCType::Float32 | PhiCType::Float64,
                    ) => {
                        let value = thread.builder.ins().fsub(left.value, right.value);
                        to.push(&mut thread.builder, PhiCValue::new(left.type_decl, value))?;
                    }
                    (
                        PhiCType::Int8 | PhiCType::Int16 | PhiCType::Int32 | PhiCType::Int64,
                        PhiCType::Int8 | PhiCType::Int16 | PhiCType::Int32 | PhiCType::Int64,
                    ) => {
                        let value = thread.builder.ins().isub(left.value, right.value);
                        to.push(&mut thread.builder, PhiCValue::new(left.type_decl, value))?;
                    }
                    _ => {}
                }
            }
            PhiCInstruction::Mul(from, to) => {
                let from = thread
                    .slots
                    .get_mut(from)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let right = from.pop(&mut thread.builder)?;
                let left = from.pop(&mut thread.builder)?;
                let to = thread
                    .slots
                    .get_mut(to)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                match (left.type_decl, right.type_decl) {
                    (
                        PhiCType::Float32 | PhiCType::Float64,
                        PhiCType::Float32 | PhiCType::Float64,
                    ) => {
                        let value = thread.builder.ins().fmul(left.value, right.value);
                        to.push(&mut thread.builder, PhiCValue::new(left.type_decl, value))?;
                    }
                    (
                        PhiCType::Int8 | PhiCType::Int16 | PhiCType::Int32 | PhiCType::Int64,
                        PhiCType::Int8 | PhiCType::Int16 | PhiCType::Int32 | PhiCType::Int64,
                    ) => {
                        let value = thread.builder.ins().imul(left.value, right.value);
                        to.push(&mut thread.builder, PhiCValue::new(left.type_decl, value))?;
                    }
                    _ => {}
                }
            }
            PhiCInstruction::Div(from, to) => {
                let from = thread
                    .slots
                    .get_mut(from)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let right = from.pop(&mut thread.builder)?;
                let left = from.pop(&mut thread.builder)?;
                let to = thread
                    .slots
                    .get_mut(to)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                match (left.type_decl, right.type_decl) {
                    (
                        PhiCType::Float32 | PhiCType::Float64,
                        PhiCType::Float32 | PhiCType::Float64,
                    ) => {
                        let value = thread.builder.ins().fdiv(left.value, right.value);
                        to.push(&mut thread.builder, PhiCValue::new(left.type_decl, value))?;
                    }
                    (
                        PhiCType::Int8 | PhiCType::Int16 | PhiCType::Int32 | PhiCType::Int64,
                        PhiCType::Int8 | PhiCType::Int16 | PhiCType::Int32 | PhiCType::Int64,
                    ) => {
                        let value = thread.builder.ins().sdiv(left.value, right.value);
                        to.push(&mut thread.builder, PhiCValue::new(left.type_decl, value))?;
                    }
                    _ => {}
                }
            }
            PhiCInstruction::Rem(from, to) => {
                let from = thread
                    .slots
                    .get_mut(from)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let right = from.pop(&mut thread.builder)?;
                let left = from.pop(&mut thread.builder)?;
                let to = thread
                    .slots
                    .get_mut(to)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                match (left.type_decl, right.type_decl) {
                    (
                        PhiCType::Int8 | PhiCType::Int16 | PhiCType::Int32 | PhiCType::Int64,
                        PhiCType::Int8 | PhiCType::Int16 | PhiCType::Int32 | PhiCType::Int64,
                    ) => {
                        let value = thread.builder.ins().srem(left.value, right.value);
                        to.push(&mut thread.builder, PhiCValue::new(left.type_decl, value))?;
                    }
                    _ => {}
                }
            }
            PhiCInstruction::Min(from, to) => {
                let from = thread
                    .slots
                    .get_mut(from)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let right = from.pop(&mut thread.builder)?;
                let left = from.pop(&mut thread.builder)?;
                let to = thread
                    .slots
                    .get_mut(to)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                match (left.type_decl, right.type_decl) {
                    (
                        PhiCType::Float32 | PhiCType::Float64,
                        PhiCType::Float32 | PhiCType::Float64,
                    ) => {
                        let value = thread.builder.ins().fmin(left.value, right.value);
                        to.push(&mut thread.builder, PhiCValue::new(left.type_decl, value))?;
                    }
                    (
                        PhiCType::Int8 | PhiCType::Int16 | PhiCType::Int32 | PhiCType::Int64,
                        PhiCType::Int8 | PhiCType::Int16 | PhiCType::Int32 | PhiCType::Int64,
                    ) => {
                        let value = thread.builder.ins().smin(left.value, right.value);
                        to.push(&mut thread.builder, PhiCValue::new(left.type_decl, value))?;
                    }
                    _ => {}
                }
            }
            PhiCInstruction::Max(from, to) => {
                let from = thread
                    .slots
                    .get_mut(from)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let right = from.pop(&mut thread.builder)?;
                let left = from.pop(&mut thread.builder)?;
                let to = thread
                    .slots
                    .get_mut(to)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                match (left.type_decl, right.type_decl) {
                    (
                        PhiCType::Float32 | PhiCType::Float64,
                        PhiCType::Float32 | PhiCType::Float64,
                    ) => {
                        let value = thread.builder.ins().fmax(left.value, right.value);
                        to.push(&mut thread.builder, PhiCValue::new(left.type_decl, value))?;
                    }
                    (
                        PhiCType::Int8 | PhiCType::Int16 | PhiCType::Int32 | PhiCType::Int64,
                        PhiCType::Int8 | PhiCType::Int16 | PhiCType::Int32 | PhiCType::Int64,
                    ) => {
                        let value = thread.builder.ins().smax(left.value, right.value);
                        to.push(&mut thread.builder, PhiCValue::new(left.type_decl, value))?;
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }
}
