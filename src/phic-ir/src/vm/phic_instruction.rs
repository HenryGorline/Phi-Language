use crate::vm::mem::phic_heap::PhiCHeap;
use crate::vm::mem::phic_var::PhiCIRVar;
use crate::vm::phic_functions::{call_phi_alloc, call_phi_in_bounds};
use crate::vm::phic_thread::PhiCThread;
use crate::vm::phic_vm::PhiCVM;
use crate::vm::phic_vm_error::PhiCVMError;
use crate::vm::types::phic_type::PhiCIRType;
use crate::vm::types::phic_value::PhiCIRValue;
use cranelift::prelude::types::{I8, I16, I32, I64};
use cranelift::prelude::{
    AbiParam, FloatCC, InstBuilder, IntCC, MemFlags, Signature, StackSlotData, StackSlotKind,
    TrapCode, Value,
};
use cranelift_jit::JITModule;
use cranelift_module::{Linkage, Module};
use indexmap::IndexMap;

#[derive(Clone, Debug, PartialEq)]
pub enum PhiCInstruction {
    Push(PhiCPushOperands),
    Dup,
    Pop,

    Var(String, PhiCVarOperands),
    Get(String, PhiCAccessOperands),
    Set(String),
    Mov(String),
    LoadPtr,
    StorePtr,
    LoadArray(PhiCAccessOperands),
    StoreArray,
    New(PhiCNewOperands),
    NextScope,
    PrevScope,

    Return,
    Exit,
    Throw(String),
    Label(String),
    Jump(String),
    Branch(String, String),
    Call(String),

    CallVirtual(String, String),
    Instant(String),
    GetObject(String, String),
    SetObject(String, String),
    As(PhiCIRType),

    Add,
    Sub,
    Mul,
    Div,
    Rem,

    Gt,
    Gte,
    Lt,
    Lte,
    Eq,
    Neq,

    And,
    Or,
    Xor,
    Shl,
    Shr,
    Not,
    Select,
}
#[derive(Clone, Debug, PartialEq)]
pub enum PhiCPushOperands {
    Direct(PhiCIRType, Value),
    Bool(bool),
    Char(char),
    Float32(f32),
    Float64(f64),
    Int8(i8),
    Int16(i16),
    Int32(i32),
    Int64(i64),
    Bit8(i8),
    Bit16(i16),
    Bit32(i32),
    Bit64(i64),
}
#[derive(Clone, Debug, PartialEq)]
pub enum PhiCVarOperands {
    Typed(PhiCIRType, bool),
    Untyped(bool),
    Valued,
}
#[derive(Clone, Debug, PartialEq)]
pub enum PhiCAccessOperands {
    Load,
    Addr,
}
#[derive(Clone, Debug, PartialEq)]
pub enum PhiCNewOperands {
    Typed(PhiCIRType, i64),
    Single,
    Array,
    Span,
    Slice,
}

impl PhiCInstruction {
    pub fn execute(
        &self,
        vm: &PhiCVM,
        jit: &mut JITModule,
        thread: &mut PhiCThread,
    ) -> Result<(), PhiCVMError> {
        match self {
            PhiCInstruction::Push(operands) => match operands {
                PhiCPushOperands::Direct(type_decl, value) => thread
                    .stack
                    .push(PhiCIRValue::new(type_decl.clone(), *value)),
                PhiCPushOperands::Bool(bool) => {
                    let value = thread.builder.ins().iconst(I8, *bool as i64);
                    thread.stack.push(PhiCIRValue::new(PhiCIRType::Bool, value))
                }
                PhiCPushOperands::Char(char) => {
                    let value = thread.builder.ins().iconst(I16, *char as i64);
                    thread.stack.push(PhiCIRValue::new(PhiCIRType::Char, value))
                }
                PhiCPushOperands::Float32(float) => {
                    let value = thread.builder.ins().f32const(*float);
                    thread
                        .stack
                        .push(PhiCIRValue::new(PhiCIRType::Float32, value))
                }
                PhiCPushOperands::Float64(float) => {
                    let value = thread.builder.ins().f64const(*float);
                    thread
                        .stack
                        .push(PhiCIRValue::new(PhiCIRType::Float64, value))
                }
                PhiCPushOperands::Int8(int) => {
                    let value = thread.builder.ins().iconst(I8, *int as i64);
                    thread.stack.push(PhiCIRValue::new(PhiCIRType::Int8, value))
                }
                PhiCPushOperands::Int16(int) => {
                    let value = thread.builder.ins().iconst(I16, *int as i64);
                    thread
                        .stack
                        .push(PhiCIRValue::new(PhiCIRType::Int16, value))
                }
                PhiCPushOperands::Int32(int) => {
                    let value = thread.builder.ins().iconst(I32, *int as i64);
                    thread
                        .stack
                        .push(PhiCIRValue::new(PhiCIRType::Int32, value))
                }
                PhiCPushOperands::Int64(int) => {
                    let value = thread.builder.ins().iconst(I64, *int as i64);
                    thread
                        .stack
                        .push(PhiCIRValue::new(PhiCIRType::Int64, value))
                }
                PhiCPushOperands::Bit8(bit) => {
                    let value = thread.builder.ins().iconst(I8, *bit as i64);
                    thread.stack.push(PhiCIRValue::new(PhiCIRType::Bit8, value))
                }
                PhiCPushOperands::Bit16(bit) => {
                    let value = thread.builder.ins().iconst(I16, *bit as i64);
                    thread
                        .stack
                        .push(PhiCIRValue::new(PhiCIRType::Bit16, value))
                }
                PhiCPushOperands::Bit32(bit) => {
                    let value = thread.builder.ins().iconst(I32, *bit as i64);
                    thread
                        .stack
                        .push(PhiCIRValue::new(PhiCIRType::Bit32, value))
                }
                PhiCPushOperands::Bit64(bit) => {
                    let value = thread.builder.ins().iconst(I64, *bit as i64);
                    thread
                        .stack
                        .push(PhiCIRValue::new(PhiCIRType::Bit64, value))
                }
            },
            PhiCInstruction::Dup => {
                let value = thread.stack.pop();
                if let Ok(value) = value {
                    thread.stack.push(value.clone());
                    thread.stack.push(value);
                }
            }
            PhiCInstruction::Pop => {
                thread.stack.pop()?;
            }
            PhiCInstruction::Var(name, operands) => match operands {
                PhiCVarOperands::Typed(type_decl, bool) => {
                    let slot = thread.builder.create_sized_stack_slot(StackSlotData::new(
                        StackSlotKind::ExplicitSlot,
                        type_decl.layout().size(),
                        1,
                    ));
                    let value = thread.stack.pop();
                    if let Ok(value) = value {
                        if !type_decl.is(vm,&value.type_decl)? {
                            return Err(PhiCVMError::TypeError(format!(
                                "Cannot assign variable '{}' of type '{}' to type {}",
                                name.clone(),
                                type_decl.to_string(),
                                value.type_decl.to_string()
                            )));
                        }
                        thread.builder.ins().stack_store(value.value, slot, 0);
                        let mutability = if *bool { Some(true) } else { None };
                        thread.vars.last_mut().unwrap().insert(
                            name.clone(),
                            PhiCIRVar::new(type_decl.clone(), Some(slot), mutability),
                        );
                    } else {
                        let mutability = if *bool { Some(false) } else { None };
                        thread.vars.last_mut().unwrap().insert(
                            name.clone(),
                            PhiCIRVar::new(type_decl.clone(), Some(slot), mutability),
                        );
                    }
                }
                PhiCVarOperands::Untyped(bool) => {
                    let value = thread.stack.pop();
                    if let Ok(value) = value {
                        let slot = thread.builder.create_sized_stack_slot(StackSlotData::new(
                            StackSlotKind::ExplicitSlot,
                            value.type_decl.layout().size(),
                            1,
                        ));
                        thread.builder.ins().stack_store(value.value, slot, 0);
                        let mutability = if *bool { Some(true) } else { None };
                        thread.vars.last_mut().unwrap().insert(
                            name.clone(),
                            PhiCIRVar::new(value.type_decl.clone(), Some(slot), mutability),
                        );
                    } else {
                    }
                }
                PhiCVarOperands::Valued => {
                    let value = thread.stack.pop()?;
                    if let Some(slot) = value.slot {
                        thread.vars.last_mut().unwrap().insert(
                            name.clone(),
                            PhiCIRVar::new(value.type_decl.clone(), Some(slot), Some(true)),
                        );
                    } else {
                        return Err(PhiCVMError::InvalidState(format!(
                            "Variable '{}' is uninitialized",
                            name
                        )));
                    }
                }
            },
            PhiCInstruction::Get(name, operands) => {
                let var = thread.get_var(&name)?;
                if let Some(false) = var.mutability {
                    return Err(PhiCVMError::InvalidState(format!(
                        "Variable '{}' is unassigned",
                        name
                    )));
                }
                if var.slot.is_none() {
                    return Err(PhiCVMError::InvalidState(format!(
                        "Variable '{}' is uninitialized",
                        name
                    )));
                }
                match operands {
                    PhiCAccessOperands::Load => {
                        let value = thread.builder.ins().stack_load(
                            var.type_decl.layout().raw(),
                            var.slot.unwrap(),
                            0,
                        );
                        thread
                            .stack
                            .push(PhiCIRValue::new(var.type_decl.clone(), value));
                    }
                    PhiCAccessOperands::Addr => {
                        let value = thread.builder.ins().stack_addr(I64, var.slot.unwrap(), 0);
                        thread.stack.push(PhiCIRValue::new(
                            PhiCIRType::Ref(Box::new(var.type_decl.clone()), name.clone()),
                            value,
                        ));
                    }
                }
            }
            PhiCInstruction::Set(name) => {
                let var = thread.get_var(&name)?;
                if var.slot.is_none() {
                    return Err(PhiCVMError::InvalidIdentifier(format!(
                        "Variable '{}' is uninitialized",
                        name
                    )));
                }
                if var.mutability.is_none() {
                    return Err(PhiCVMError::InvalidState(format!(
                        "Variable '{}' is not mutable",
                        name
                    )));
                }
                let value = thread.stack.pop()?;
                match var.type_decl.clone() {
                    PhiCIRType::Ref(type_decl, _) => {
                        if !type_decl.is(vm,&value.type_decl)? {
                            return Err(PhiCVMError::InvalidState(format!(
                                "Variable '{}' is not assignable to type '{}'",
                                var.type_decl.to_string(),
                                value.type_decl.to_string()
                            )));
                        }
                        let ptr = thread.builder.ins().stack_load(I64, var.slot.unwrap(), 0);
                        thread
                            .builder
                            .ins()
                            .store(MemFlags::new(), value.value, ptr, 0);
                        let var = thread.get_var_mut(&name)?;
                        var.mutability = Some(true);
                    }
                    _ => {
                        if !var.type_decl.is(vm,&value.type_decl)? {
                            return Err(PhiCVMError::InvalidState(format!(
                                "Variable '{}' is not assignable to type '{}'",
                                var.type_decl.to_string(),
                                value.type_decl.to_string()
                            )));
                        }
                        thread
                            .builder
                            .ins()
                            .stack_store(value.value, var.slot.unwrap(), 0);
                        let var = thread.get_var_mut(&name)?;
                        var.mutability = Some(true);
                    }
                }
            }
            PhiCInstruction::Mov(name) => {
                let value = PhiCIRValue::from_var(thread, &name)?;
                thread.stack.push(value);
            }

            PhiCInstruction::LoadPtr => {
                let ptr = thread.stack.pop()?;
                match ptr.type_decl.clone() {
                    PhiCIRType::Ptr(type_decl) => {
                        let load = thread.builder.ins().load(
                            type_decl.layout().raw(),
                            MemFlags::new(),
                            ptr.value,
                            0,
                        );
                        thread
                            .stack
                            .push(PhiCIRValue::new(*type_decl.clone(), load));
                    }
                    _ => {}
                }
            }
            PhiCInstruction::StorePtr => {
                let ptr = thread.stack.pop()?;
                let value = thread.stack.pop()?;
                match ptr.type_decl.clone() {
                    PhiCIRType::Ptr(ptr_type) => {
                        if !ptr_type.is(vm,&value.type_decl)? {
                            return Err(PhiCVMError::InvalidState(format!(
                                "Variable '{}' is not assignable to type '{}'",
                                ptr_type.to_string(),
                                value.type_decl.to_string()
                            )));
                        }
                        thread
                            .builder
                            .ins()
                            .store(MemFlags::new(), value.value, ptr.value, 0);
                    }
                    _ => {}
                }
            }
            PhiCInstruction::LoadArray(operands) => {
                let ptr = thread.stack.pop()?;
                let index = thread.stack.pop()?;
                match ptr.type_decl.clone() {
                    PhiCIRType::Array(type_decl, len) => {
                        let length = thread.builder.ins().iconst(I64, len as i64);
                        call_phi_in_bounds(jit, &mut thread.builder, index.value, length);
                        let offset = thread
                            .builder
                            .ins()
                            .imul_imm(index.value, type_decl.layout().size() as i64);
                        let addr = thread.builder.ins().iadd(ptr.value, offset);
                        match operands {
                            PhiCAccessOperands::Load => {
                                let load = thread.builder.ins().load(
                                    type_decl.layout().raw(),
                                    MemFlags::new(),
                                    addr,
                                    0,
                                );
                                thread
                                    .stack
                                    .push(PhiCIRValue::new(*type_decl.clone(), load));
                            }
                            PhiCAccessOperands::Addr => {
                                thread.stack.push(PhiCIRValue::new(
                                    PhiCIRType::Ptr(Box::new(*type_decl.clone())),
                                    addr,
                                ));
                            }
                        }
                    }
                    PhiCIRType::Span(type_decl) => {
                        let slice_ptr =
                            thread
                                .builder
                                .ins()
                                .load(I64, MemFlags::new(), ptr.value, 0);
                        let slice_len =
                            thread
                                .builder
                                .ins()
                                .load(I64, MemFlags::new(), ptr.value, 8);
                        call_phi_in_bounds(jit, &mut thread.builder, index.value, slice_len);
                        let offset = thread
                            .builder
                            .ins()
                            .imul_imm(index.value, type_decl.layout().size() as i64);
                        let addr = thread.builder.ins().iadd(slice_ptr, offset);
                        match operands {
                            PhiCAccessOperands::Load => {
                                let load = thread.builder.ins().load(
                                    type_decl.layout().raw(),
                                    MemFlags::new(),
                                    addr,
                                    0,
                                );
                                thread
                                    .stack
                                    .push(PhiCIRValue::new(*type_decl.clone(), load));
                            }
                            PhiCAccessOperands::Addr => {
                                thread.stack.push(PhiCIRValue::new(
                                    PhiCIRType::Ptr(Box::new(*type_decl.clone())),
                                    addr,
                                ));
                            }
                        }
                    }
                    PhiCIRType::Slice(type_decl) => {
                        let slice_ptr =
                            thread
                                .builder
                                .ins()
                                .load(I64, MemFlags::new(), ptr.value, 0);
                        let slice_len =
                            thread
                                .builder
                                .ins()
                                .load(I64, MemFlags::new(), ptr.value, 8);
                        call_phi_in_bounds(jit, &mut thread.builder, index.value, slice_len);
                        let offset = thread
                            .builder
                            .ins()
                            .imul_imm(index.value, type_decl.layout().size() as i64);
                        let addr = thread.builder.ins().iadd(slice_ptr, offset);
                        match operands {
                            PhiCAccessOperands::Load => {
                                let load = thread.builder.ins().load(
                                    type_decl.layout().raw(),
                                    MemFlags::new(),
                                    addr,
                                    0,
                                );
                                thread
                                    .stack
                                    .push(PhiCIRValue::new(*type_decl.clone(), load));
                            }
                            PhiCAccessOperands::Addr => {
                                thread.stack.push(PhiCIRValue::new(
                                    PhiCIRType::Ptr(Box::new(*type_decl.clone())),
                                    addr,
                                ));
                            }
                        }
                    }

                    _ => {}
                }
            }
            PhiCInstruction::StoreArray => {
                let ptr = thread.stack.pop()?;
                let value = thread.stack.pop()?;
                let index = thread.stack.pop()?;
                match ptr.type_decl.clone() {
                    PhiCIRType::Array(ptr_type, len) => {
                        let length = thread.builder.ins().iconst(I64, len as i64);
                        call_phi_in_bounds(jit, &mut thread.builder, index.value, length);
                        if !ptr_type.is(vm,&value.type_decl)? {
                            return Err(PhiCVMError::InvalidState(format!(
                                "Variable '{}' is not assignable to type '{}'",
                                ptr_type.to_string(),
                                value.type_decl.to_string()
                            )));
                        }
                        let offset = thread
                            .builder
                            .ins()
                            .imul_imm(index.value, ptr_type.layout().size() as i64);
                        let addr = thread.builder.ins().iadd(ptr.value, offset);
                        thread
                            .builder
                            .ins()
                            .store(MemFlags::new(), value.value, addr, 0);
                    }
                    PhiCIRType::Span(type_decl) => {
                        let slice_ptr =
                            thread
                                .builder
                                .ins()
                                .load(I64, MemFlags::new(), ptr.value, 0);
                        let slice_len =
                            thread
                                .builder
                                .ins()
                                .load(I64, MemFlags::new(), ptr.value, 8);
                        call_phi_in_bounds(jit, &mut thread.builder, index.value, slice_len);
                        let offset = thread
                            .builder
                            .ins()
                            .imul_imm(index.value, type_decl.layout().size() as i64);
                        let addr = thread.builder.ins().iadd(slice_ptr, offset);
                        thread
                            .builder
                            .ins()
                            .store(MemFlags::new(), value.value, addr, 0);
                    }
                    PhiCIRType::Slice(type_decl) => {
                        let slice_ptr =
                            thread
                                .builder
                                .ins()
                                .load(I64, MemFlags::new(), ptr.value, 0);
                        let slice_len =
                            thread
                                .builder
                                .ins()
                                .load(I64, MemFlags::new(), ptr.value, 8);
                        call_phi_in_bounds(jit, &mut thread.builder, index.value, slice_len);
                        let offset = thread
                            .builder
                            .ins()
                            .imul_imm(index.value, type_decl.layout().size() as i64);
                        let addr = thread.builder.ins().iadd(slice_ptr, offset);
                        thread
                            .builder
                            .ins()
                            .store(MemFlags::new(), value.value, addr, 0);
                    }

                    _ => {}
                }
            }
            PhiCInstruction::New(operands) => match operands {
                PhiCNewOperands::Typed(type_decl, length) => {
                    let layout_size = type_decl.layout().size();
                    let slot = thread.builder.create_sized_stack_slot(StackSlotData::new(
                        StackSlotKind::ExplicitSlot,
                        layout_size * *length as u32,
                        1,
                    ));
                    let addr = thread.builder.ins().stack_addr(I64, slot, 0);
                    thread.stack.push(PhiCIRValue::new(
                        PhiCIRType::Ptr(Box::new(type_decl.clone())),
                        addr,
                    ));
                }
                PhiCNewOperands::Single => {
                    let type_decl = thread.stack.pop()?.type_decl.clone();
                    let slot = thread.builder.create_sized_stack_slot(StackSlotData::new(
                        StackSlotKind::ExplicitSlot,
                        type_decl.layout().size(),
                        1,
                    ));
                    let addr = thread.builder.ins().stack_addr(I64, slot, 0);
                    thread.stack.push(PhiCIRValue::new(
                        PhiCIRType::Ptr(Box::new(type_decl.clone())),
                        addr,
                    ));
                }
                PhiCNewOperands::Array => {
                    let mut values = vec![];
                    for _ in 0..thread.stack.values.len() {
                        let value = thread.stack.pop()?;
                        values.push(value);
                    }
                    let type_decl = values[0].type_decl.clone();
                    for i in 1..values.len() {
                        if !type_decl.is(vm,&values[i].type_decl)?{
                            return Err(PhiCVMError::TypeError(format!(
                                "Type '{}' is not assignable to type '{}'",
                                values[i].type_decl.to_string(),
                                type_decl.to_string()
                            )));
                        }
                    }
                    let layout_size = type_decl.layout().size();
                    let slot = thread.builder.create_sized_stack_slot(StackSlotData::new(
                        StackSlotKind::ExplicitSlot,
                        layout_size * values.len() as u32,
                        1,
                    ));
                    for (i, value) in values.iter().rev().enumerate() {
                        thread.builder.ins().stack_store(
                            value.value,
                            slot,
                            i as i32 * type_decl.layout().size() as i32,
                        );
                    }
                    let addr = thread.builder.ins().stack_addr(I64, slot, 0);
                    thread.stack.push(PhiCIRValue::new(
                        PhiCIRType::Array(Box::new(type_decl.clone()), values.len() as u32),
                        addr,
                    ));
                }
                PhiCNewOperands::Span => {
                    let mut values = vec![];
                    for _ in 0..thread.stack.values.len() {
                        let value = thread.stack.pop()?;
                        values.push(value);
                    }
                    let type_decl = values[0].type_decl.clone();
                    for i in 1..values.len() {
                        if !type_decl.is(vm,&values[i].type_decl)? {
                            return Err(PhiCVMError::TypeError(format!(
                                "Type '{}' is not assignable to type '{}'",
                                values[i].type_decl.to_string(),
                                type_decl.to_string()
                            )));
                        }
                    }
                    let layout_size = type_decl.layout().size();
                    let slot = thread.builder.create_sized_stack_slot(StackSlotData::new(
                        StackSlotKind::ExplicitSlot,
                        layout_size * values.len() as u32,
                        1,
                    ));
                    for (i, value) in values.iter().rev().enumerate() {
                        thread.builder.ins().stack_store(
                            value.value,
                            slot,
                            i as i32 * type_decl.layout().size() as i32,
                        );
                    }
                    let addr = thread.builder.ins().stack_addr(I64, slot, 0);
                    thread.stack.push(PhiCIRValue::new(
                        PhiCIRType::Span(Box::new(type_decl.clone())),
                        addr,
                    ));
                }
                PhiCNewOperands::Slice => {
                    let mut values = vec![];
                    for _ in 0..thread.stack.values.len() {
                        let value = thread.stack.pop()?;
                        values.push(value);
                    }
                    let type_decl = values[0].type_decl.clone();
                    for i in 1..values.len() {
                        if !type_decl.is(vm,&values[i].type_decl)? {
                            return Err(PhiCVMError::TypeError(format!(
                                "Type '{}' is not assignable to type '{}'",
                                values[i].type_decl.to_string(),
                                type_decl.to_string()
                            )));
                        }
                    }
                    let layout_size = type_decl.layout().size();
                    let array_slot = thread.builder.create_sized_stack_slot(StackSlotData::new(
                        StackSlotKind::ExplicitSlot,
                        layout_size * values.len() as u32,
                        1,
                    ));
                    for (i, value) in values.iter().rev().enumerate() {
                        thread.builder.ins().stack_store(
                            value.value,
                            array_slot,
                            i as i32 * type_decl.layout().size() as i32,
                        );
                    }
                    let addr = thread.builder.ins().stack_addr(I64, array_slot, 0);
                    let slice_slot = thread.builder.create_sized_stack_slot(StackSlotData::new(
                        StackSlotKind::ExplicitSlot,
                        16,
                        1,
                    ));
                    thread.builder.ins().stack_store(addr, slice_slot, 0);
                    let len = thread.builder.ins().iconst(I64, values.len() as i64);
                    thread.builder.ins().stack_store(len, slice_slot, 8);
                    let addr = thread.builder.ins().stack_addr(I64, slice_slot, 0);
                    thread.stack.push(PhiCIRValue::new(
                        PhiCIRType::Slice(Box::new(type_decl.clone())),
                        addr,
                    ));
                }
            },
            PhiCInstruction::NextScope => {
                thread.vars.push(IndexMap::new());
            }
            PhiCInstruction::PrevScope => {
                thread.vars.pop();
            }
            PhiCInstruction::Return => {
                let mut values = vec![];
                for i in 0..thread.stack.values.len() {
                    let value = thread.stack.pop()?;
                    if !thread.return_types[i].is(vm,&value.type_decl)? {
                        return Err(PhiCVMError::TypeError(format!(
                            "Return value {} is not assignable to return type '{}'",
                            i,
                            thread.return_types[i].to_string()
                        )));
                    }
                    values.push(value.value);
                }
                thread.builder.ins().return_(values.as_slice());
            }
            PhiCInstruction::Exit => {
                thread.builder.ins().trap(TrapCode::unwrap_user(1));
            }
            PhiCInstruction::Throw(name) => {
                return Err(PhiCVMError::RuntimeError(name.to_string()));
            }
            PhiCInstruction::Label(name) => {
                let block = thread.get_or_create_label(name.clone());
                thread.builder.switch_to_block(block);
            }
            PhiCInstruction::Jump(name) => {
                let block = thread.get_or_create_label(name.clone());
                thread.builder.ins().jump(block, &[]);
            }
            PhiCInstruction::Branch(then, else_) => {
                let value = thread.stack.pop()?;
                if !value.type_decl.is(vm,&PhiCIRType::Bool)? {
                    return Err(PhiCVMError::TypeError(String::from(
                        "Condition must be boolean",
                    )));
                }
                let then_block = thread.get_or_create_label(then.clone());
                let else_block = thread.get_or_create_label(else_.clone());
                thread
                    .builder
                    .ins()
                    .brif(value.value, then_block, &[], else_block, &[]);
            }
            PhiCInstruction::Call(name) => {
                if !vm.externs.contains_key(name) {
                    let reference = thread.get_func_call(vm, jit, &name)?;
                    let mut values = vec![];
                    for (value, param) in thread.stack.values.iter().zip(reference.params.iter()) {
                        if !param.1.type_decl.is(vm,&value.type_decl)? {
                            return Err(PhiCVMError::TypeError(format!(
                                "Parameter type '{}' is not assignable to type '{}'",
                                param.1.type_decl.to_string(),
                                value.type_decl.to_string()
                            )));
                        }
                        values.push(value.value);
                    }
                    let call = thread
                        .builder
                        .ins()
                        .call(reference.func_ref, values.as_slice());
                    thread.stack.clear();
                    let results = thread.builder.inst_results(call).to_vec();
                    for (type_decl, value) in reference.return_types.iter().zip(results.iter()) {
                        thread
                            .stack
                            .push(PhiCIRValue::new(type_decl.clone(), *value));
                    }
                } else {
                    let mut values = vec![];
                    let extern_function = vm.get_extern_function(&name)?;
                    let mut signature = Signature::new(jit.isa().default_call_conv());
                    for (value, param) in thread
                        .stack
                        .values
                        .iter()
                        .zip(extern_function.parameters.iter())
                    {
                        if !param.1.is(vm,&value.type_decl)? {
                            return Err(PhiCVMError::TypeError(format!(
                                "Parameter type '{}' is not assignable to type '{}'",
                                param.1.to_string(),
                                value.type_decl.to_string()
                            )));
                        }
                        values.push(value.value);
                        signature.params.push(AbiParam::new(param.1.layout().raw()));
                    }
                    let func = jit
                        .declare_function(&name, Linkage::Import, &signature)
                        .unwrap();
                    let func_ref = jit.declare_func_in_func(func, thread.builder.func);
                    let call = thread.builder.ins().call(func_ref, values.as_slice());
                    thread.stack.clear();
                    let results = thread.builder.inst_results(call).to_vec();
                    for (type_decl, value) in
                        extern_function.return_types.iter().zip(results.iter())
                    {
                        thread
                            .stack
                            .push(PhiCIRValue::new(type_decl.clone(), *value));
                    }
                }
            }
            PhiCInstruction::CallVirtual(var_name, method_name) => {
                let var = thread.get_var(var_name)?;
                match var.type_decl.clone() {
                    PhiCIRType::Class(class_name) => {
                        let class = vm.get_class(&class_name)?;
                        let method =
                            vm.get_function(&format!("{}.{}", class.name, method_name.clone()))?;
                        if var.mutability.is_none() && method.segment.is_mutator() {
                            return Err(PhiCVMError::InvalidState(format!(
                                "Cannot call mutator method '{}' on immutable variable '{}'",
                                method.name, var_name
                            )));
                        }
                        let reference = thread.get_func_call(vm, jit, &method.name)?;
                        let var_value = thread.builder.ins().stack_load(
                            var.type_decl.layout().raw(),
                            var.slot.unwrap(),
                            0,
                        );
                        let mut values = vec![var_value];
                        for (value, param) in
                            thread.stack.values.iter().zip(reference.params.iter())
                        {
                            if !param.1.type_decl.is(vm,&value.type_decl)? {
                                return Err(PhiCVMError::TypeError(format!(
                                    "Type {} is not assignable to parameter type '{}'",
                                    value.type_decl.to_string(),
                                    param.1.type_decl.to_string()
                                )));
                            }
                            values.push(value.value);
                        }
                        let call = thread
                            .builder
                            .ins()
                            .call(reference.func_ref, values.as_slice());
                        thread.stack.clear();
                        let results = thread.builder.inst_results(call).to_vec();
                        for (type_decl, value) in reference.return_types.iter().zip(results.iter())
                        {
                            thread
                                .stack
                                .push(PhiCIRValue::new(type_decl.clone(), *value));
                        }
                    }
                    PhiCIRType::Interface(interface_name) => {
                        let interface = vm.peek_module()?.interfaces.get(&interface_name)
                            .ok_or(PhiCVMError::InvalidIdentifier(format!("Interface '{}' not found", interface_name)))?;
                        let interface_func = interface.functions.get(method_name)
                            .ok_or(PhiCVMError::InvalidIdentifier(format!("Method '{}' not found in interface '{}'", method_name, interface_name)))?;
                        let object_ptr = thread.builder.ins().stack_load(I64, var.slot.unwrap(), 0);
                        let function_table_ptr = thread.builder.ins().load(I64, MemFlags::new(), object_ptr, 8);
                        
                        let (method_index, _) = interface.functions.iter().enumerate()
                            .find(|(_, (name, _))| *name == method_name)
                            .map(|(index, _)| (index, ()))
                            .ok_or(PhiCVMError::InvalidIdentifier(format!("Method '{}' not found in interface '{}'", method_name, interface_name)))?;
                        let function_ptr_addr = thread.builder.ins().iadd_imm(function_table_ptr, (method_index * 8) as i64);
                        let function_ptr = thread.builder.ins().load(I64, MemFlags::new(), function_ptr_addr, 0);
                        
                        let mut signature = Signature::new(jit.isa().default_call_conv());
                        signature.params.push(AbiParam::new(I64));
                        for param in interface_func.parameters.values() {
                            signature.params.push(AbiParam::new(param.type_decl.layout().raw()));
                        }
                        for ret in interface_func.return_types.iter() {
                            if *ret != PhiCIRType::Void {
                                signature.returns.push(AbiParam::new(ret.layout().raw()));
                            }
                        }
                        let mut values = vec![object_ptr];
                        for (value, param) in
                            thread.stack.values.iter().zip(interface_func.parameters.values())
                        {
                            if !param.type_decl.is(vm,&value.type_decl)? {
                                return Err(PhiCVMError::TypeError(format!(
                                    "Type {} is not assignable to parameter type '{}'",
                                    value.type_decl.to_string(),
                                    param.type_decl.to_string()
                                )));
                            }
                            values.push(value.value);
                        }
                        let signature_ref = thread.builder.import_signature(signature);
                        let call = thread.builder.ins().call_indirect(signature_ref, function_ptr, values.as_slice());
                        thread.stack.clear();
                        let results = thread.builder.inst_results(call).to_vec();
                        for (type_decl, value) in interface_func.return_types.iter().zip(results.iter())
                        {
                            thread
                                .stack
                                .push(PhiCIRValue::new(type_decl.clone(), *value));
                        }
                    }
                    _ => {
                        return Err(PhiCVMError::TypeError(format!(
                            "Variable '{}' is not callable",
                            var_name
                        )));
                    }
                }
            }
            PhiCInstruction::Instant(name) => {
                let class = vm.get_class(name)?;
                let property_size = thread.builder.ins().iconst(I64, class.size() as i64);
                let heap_ptr = thread.builder.ins().iconst(I64, &vm.heap as *const _ as i64);
                let property_ptr = call_phi_alloc(jit, &mut thread.builder, heap_ptr, property_size);

                let mut function_table_size = 0;
                for (interface_name, _) in &vm.peek_module()?.interfaces {
                    if vm.class_implements_interface(&name, interface_name)? {
                        let interface = vm.peek_module()?.interfaces.get(interface_name).unwrap();
                        function_table_size += interface.functions.len();
                    }
                }
                let function_table_size = thread.builder.ins().iconst(I64, (function_table_size * 8) as i64);
                let function_table_ptr = call_phi_alloc(jit, &mut thread.builder, heap_ptr, function_table_size);
                
                let mut offset = 0;
                for (interface_name, interface) in &vm.peek_module()?.interfaces {
                    if vm.class_implements_interface(&name, interface_name)? {
                        for (method_name, _) in &interface.functions {
                            let function_name = format!("{}.{}",name,method_name);
                            if let Some(id) = vm.peek_module()?.function_ids.get(&function_name) {
                                let function_ref = jit.declare_func_in_func(*id,thread.builder.func);
                                let addr = thread.builder.ins().func_addr(I64, function_ref);
                                thread.builder.ins().store(MemFlags::new(), addr, function_table_ptr, offset);
                                offset += 8;
                            }
                        }
                    }
                }
                let object_layout = thread.builder.create_sized_stack_slot(StackSlotData::new(
                    StackSlotKind::ExplicitSlot,
                    16,
                    1
                ));
                thread
                    .builder
                    .ins()
                    .stack_store(property_ptr, object_layout, 0);
                thread
                    .builder
                    .ins()
                    .stack_store(function_table_ptr, object_layout, 8);
                let object_value = thread.builder.ins().stack_addr(
                    I64,
                    object_layout,
                    0
                );
                thread
                    .stack
                    .push(PhiCIRValue::new(PhiCIRType::Class(name.clone()), object_value));
            }
            PhiCInstruction::GetObject(var_name, field_name) => {
                let var = thread.get_var(var_name)?;
                if var.slot.is_none() {
                    return Err(PhiCVMError::InvalidIdentifier(format!(
                        "Variable '{}' is uninitialized",
                        var_name
                    )));
                }
                match var.type_decl.clone() {
                    PhiCIRType::Class(name) => {
                        let object_ptr = thread.builder.ins().stack_load(
                            I64,
                            var.slot.unwrap(),
                            0,
                        );
                        let class = vm.get_class(&name)?;
                        if class.class.property_decls.contains_key(field_name) {
                            let getter = vm.get_function(&format!("{}.Get", field_name))?;
                            let reference = thread.get_func_call(vm, jit, &getter.name)?;
                            let call = thread.builder.ins().call(reference.func_ref, &[object_ptr]);
                            thread.stack.clear();
                            let results = thread.builder.inst_results(call).to_vec();
                            for (type_decl, value) in
                                reference.return_types.iter().zip(results.iter())
                            {
                                thread
                                    .stack
                                    .push(PhiCIRValue::new(type_decl.clone(), *value));
                            }
                        } else {
                            let field = class.offset(field_name.clone())?;
                            let properties_ptr = thread.builder.ins().load(
                                I64,
                                MemFlags::new(),
                                object_ptr,
                                0,
                            );
                            let property_addr = thread.builder.ins().iadd_imm(properties_ptr, field.1 as i64);
                            let loaded = thread.builder.ins().load(
                                field.0.layout().raw(),
                                MemFlags::new(),
                                property_addr,
                                0,
                            );
                            thread.stack.push(PhiCIRValue::new(field.0.clone(), loaded));
                        }
                    }
                    _ => {
                        return Err(PhiCVMError::TypeError(format!(
                            "Cannot get property '{}' from type '{}'",
                            field_name,
                            var.type_decl.to_string()
                        )));
                    }
                }
            }
            PhiCInstruction::SetObject(var_name, field_name) => {
                let var = thread.get_var(var_name)?;
                if var.slot.is_none() {
                    return Err(PhiCVMError::InvalidIdentifier(format!(
                        "Variable '{}' is uninitialized",
                        var_name
                    )));
                }
                if var.mutability.is_none() {
                    return Err(PhiCVMError::InvalidState(format!(
                        "Variable '{}' is not mutable",
                        var_name
                    )));
                }
                let value = thread.stack.pop()?;
                match var.type_decl.clone() {
                    PhiCIRType::Class(name) => {
                        let class = vm.get_class(&name)?;
                        let object_ptr = thread.builder.ins().stack_load(
                            I64,
                            var.slot.unwrap(),
                            0,
                        );
                        if class.class.property_decls.contains_key(field_name) {
                            let setter = vm.get_function(&format!("{}.Set", field_name))?;
                            let reference = thread.get_func_call(vm, jit, &setter.name)?;
                            let call = thread
                                .builder
                                .ins()
                                .call(reference.func_ref, &[object_ptr, value.value]);
                            thread.stack.clear();
                            let results = thread.builder.inst_results(call).to_vec();
                            for (type_decl, value) in
                                reference.return_types.iter().zip(results.iter())
                            {
                                thread
                                    .stack
                                    .push(PhiCIRValue::new(type_decl.clone(), *value));
                            }
                        } else {
                            let field = class.offset(field_name.clone())?;
                            if !field.0.is(vm,&value.type_decl)? {
                                return Err(PhiCVMError::TypeError(format!(
                                    "Type {} is not assignable to field type '{}'",
                                    value.type_decl.to_string(),
                                    field.0.to_string()
                                )));
                            }
                            let properties_ptr = thread.builder.ins().load(
                                I64,
                                MemFlags::new(),
                                object_ptr,
                                0,
                            );
                            let property_addr = thread.builder.ins().iadd_imm(properties_ptr, field.1 as i64);
                            thread
                                .builder
                                .ins()
                                .store(MemFlags::new(), value.value, property_addr, 0);
                        }
                    }
                    _ => {
                        return Err(PhiCVMError::TypeError(format!(
                            "Cannot set property '{}' on type '{}'",
                            field_name,
                            var.type_decl.to_string()
                        )));
                    }
                }
            }
            PhiCInstruction::As(type_decl) => {
                let value = thread.stack.pop()?;
                if value.type_decl == PhiCIRType::Unknown {
                    thread.stack.push(PhiCIRValue{
                        type_decl: type_decl.clone(),
                        value: value.value,
                        slot: value.slot
                    });
                } else {
                    let original_slot = value.slot;
                    let value = type_decl.cast(vm,value, &mut thread.builder)?;
                    if let Some(slot) = original_slot {
                        thread.builder.ins().stack_store(value.value, slot, 0);
                        thread.stack.push(PhiCIRValue {
                            type_decl: value.type_decl,
                            value: value.value,
                            slot: original_slot,
                        });
                    } else {
                        thread.stack.push(value);
                    }
                }
            }
            PhiCInstruction::Add => {
                let left = thread.stack.pop()?;
                let right = thread.stack.pop()?;
                match (left.type_decl.clone(), right.type_decl) {
                    (
                        PhiCIRType::Float32 | PhiCIRType::Float64,
                        PhiCIRType::Float32 | PhiCIRType::Float64,
                    ) => {
                        let value = thread.builder.ins().fadd(left.value, right.value);
                        thread.stack.push(PhiCIRValue::new(left.type_decl, value));
                    }
                    (
                        PhiCIRType::Int8
                        | PhiCIRType::Int16
                        | PhiCIRType::Int32
                        | PhiCIRType::Int64
                        | PhiCIRType::Ptr(_),
                        PhiCIRType::Int8
                        | PhiCIRType::Int16
                        | PhiCIRType::Int32
                        | PhiCIRType::Int64,
                    ) => {
                        let value = thread.builder.ins().iadd(left.value, right.value);
                        thread.stack.push(PhiCIRValue::new(left.type_decl, value));
                    }
                    _ => {
                        return Err(PhiCVMError::TypeError(String::from(
                            "Invalid types for addition",
                        )));
                    }
                }
            }
            PhiCInstruction::Sub => {
                let left = thread.stack.pop()?;
                let right = thread.stack.pop()?;
                match (left.type_decl.clone(), right.type_decl) {
                    (
                        PhiCIRType::Float32 | PhiCIRType::Float64,
                        PhiCIRType::Float32 | PhiCIRType::Float64,
                    ) => {
                        let value = thread.builder.ins().fsub(left.value, right.value);
                        thread.stack.push(PhiCIRValue::new(left.type_decl, value));
                    }
                    (
                        PhiCIRType::Int8
                        | PhiCIRType::Int16
                        | PhiCIRType::Int32
                        | PhiCIRType::Int64,
                        PhiCIRType::Int8
                        | PhiCIRType::Int16
                        | PhiCIRType::Int32
                        | PhiCIRType::Int64,
                    ) => {
                        let value = thread.builder.ins().isub(left.value, right.value);
                        thread.stack.push(PhiCIRValue::new(left.type_decl, value));
                    }
                    _ => {
                        return Err(PhiCVMError::TypeError(String::from(
                            "Invalid types for subtraction",
                        )));
                    }
                }
            }
            PhiCInstruction::Mul => {
                let left = thread.stack.pop()?;
                let right = thread.stack.pop()?;
                match (left.type_decl.clone(), right.type_decl) {
                    (
                        PhiCIRType::Float32 | PhiCIRType::Float64,
                        PhiCIRType::Float32 | PhiCIRType::Float64,
                    ) => {
                        let value = thread.builder.ins().fmul(left.value, right.value);
                        thread.stack.push(PhiCIRValue::new(left.type_decl, value));
                    }
                    (
                        PhiCIRType::Int8
                        | PhiCIRType::Int16
                        | PhiCIRType::Int32
                        | PhiCIRType::Int64,
                        PhiCIRType::Int8
                        | PhiCIRType::Int16
                        | PhiCIRType::Int32
                        | PhiCIRType::Int64,
                    ) => {
                        let value = thread.builder.ins().imul(left.value, right.value);
                        thread.stack.push(PhiCIRValue::new(left.type_decl, value));
                    }
                    _ => {
                        return Err(PhiCVMError::TypeError(String::from(
                            "Invalid types for multiplication",
                        )));
                    }
                }
            }
            PhiCInstruction::Div => {
                let left = thread.stack.pop()?;
                let right = thread.stack.pop()?;
                match (left.type_decl.clone(), right.type_decl) {
                    (
                        PhiCIRType::Float32 | PhiCIRType::Float64,
                        PhiCIRType::Float32 | PhiCIRType::Float64,
                    ) => {
                        let value = thread.builder.ins().fdiv(left.value, right.value);
                        thread.stack.push(PhiCIRValue::new(left.type_decl, value));
                    }
                    (
                        PhiCIRType::Int8
                        | PhiCIRType::Int16
                        | PhiCIRType::Int32
                        | PhiCIRType::Int64,
                        PhiCIRType::Int8
                        | PhiCIRType::Int16
                        | PhiCIRType::Int32
                        | PhiCIRType::Int64,
                    ) => {
                        let value = thread.builder.ins().sdiv(left.value, right.value);
                        thread.stack.push(PhiCIRValue::new(left.type_decl, value));
                    }
                    _ => {
                        return Err(PhiCVMError::TypeError(String::from(
                            "Invalid types for division",
                        )));
                    }
                }
            }
            PhiCInstruction::Rem => {
                let left = thread.stack.pop()?;
                let right = thread.stack.pop()?;
                match (left.type_decl.clone(), right.type_decl) {
                    (
                        PhiCIRType::Int8
                        | PhiCIRType::Int16
                        | PhiCIRType::Int32
                        | PhiCIRType::Int64,
                        PhiCIRType::Int8
                        | PhiCIRType::Int16
                        | PhiCIRType::Int32
                        | PhiCIRType::Int64,
                    ) => {
                        let value = thread.builder.ins().srem(left.value, right.value);
                        thread.stack.push(PhiCIRValue::new(left.type_decl, value));
                    }
                    _ => {
                        return Err(PhiCVMError::TypeError(String::from(
                            "Invalid types for remainder",
                        )));
                    }
                }
            }
            PhiCInstruction::Gt => {
                let left = thread.stack.pop()?;
                let right = thread.stack.pop()?;
                match (left.type_decl.clone(), right.type_decl) {
                    (
                        PhiCIRType::Float32 | PhiCIRType::Float64,
                        PhiCIRType::Float32 | PhiCIRType::Float64,
                    ) => {
                        let value = thread.builder.ins().fcmp(
                            FloatCC::GreaterThan,
                            left.value,
                            right.value,
                        );
                        thread.stack.push(PhiCIRValue::new(PhiCIRType::Bool, value));
                    }
                    (
                        PhiCIRType::Int8
                        | PhiCIRType::Int16
                        | PhiCIRType::Int32
                        | PhiCIRType::Int64,
                        PhiCIRType::Int8
                        | PhiCIRType::Int16
                        | PhiCIRType::Int32
                        | PhiCIRType::Int64,
                    ) => {
                        let value = thread.builder.ins().icmp(
                            IntCC::SignedGreaterThan,
                            left.value,
                            right.value,
                        );
                        thread.stack.push(PhiCIRValue::new(PhiCIRType::Bool, value));
                    }
                    _ => {
                        return Err(PhiCVMError::TypeError(String::from(
                            "Invalid types for greater than",
                        )));
                    }
                }
            }
            PhiCInstruction::Gte => {
                let left = thread.stack.pop()?;
                let right = thread.stack.pop()?;
                match (left.type_decl.clone(), right.type_decl) {
                    (
                        PhiCIRType::Float32 | PhiCIRType::Float64,
                        PhiCIRType::Float32 | PhiCIRType::Float64,
                    ) => {
                        let value = thread.builder.ins().fcmp(
                            FloatCC::GreaterThanOrEqual,
                            left.value,
                            right.value,
                        );
                        thread.stack.push(PhiCIRValue::new(PhiCIRType::Bool, value));
                    }
                    (
                        PhiCIRType::Int8
                        | PhiCIRType::Int16
                        | PhiCIRType::Int32
                        | PhiCIRType::Int64,
                        PhiCIRType::Int8
                        | PhiCIRType::Int16
                        | PhiCIRType::Int32
                        | PhiCIRType::Int64,
                    ) => {
                        let value = thread.builder.ins().icmp(
                            IntCC::SignedGreaterThanOrEqual,
                            left.value,
                            right.value,
                        );
                        thread.stack.push(PhiCIRValue::new(PhiCIRType::Bool, value));
                    }
                    _ => {
                        return Err(PhiCVMError::TypeError(String::from(
                            "Invalid types for greater than or equal to",
                        )));
                    }
                }
            }
            PhiCInstruction::Lt => {
                let left = thread.stack.pop()?;
                let right = thread.stack.pop()?;
                match (left.type_decl.clone(), right.type_decl) {
                    (
                        PhiCIRType::Float32 | PhiCIRType::Float64,
                        PhiCIRType::Float32 | PhiCIRType::Float64,
                    ) => {
                        let value =
                            thread
                                .builder
                                .ins()
                                .fcmp(FloatCC::LessThan, left.value, right.value);
                        thread.stack.push(PhiCIRValue::new(PhiCIRType::Bool, value));
                    }
                    (
                        PhiCIRType::Int8
                        | PhiCIRType::Int16
                        | PhiCIRType::Int32
                        | PhiCIRType::Int64,
                        PhiCIRType::Int8
                        | PhiCIRType::Int16
                        | PhiCIRType::Int32
                        | PhiCIRType::Int64,
                    ) => {
                        let value = thread.builder.ins().icmp(
                            IntCC::SignedLessThan,
                            left.value,
                            right.value,
                        );
                        thread.stack.push(PhiCIRValue::new(PhiCIRType::Bool, value));
                    }
                    _ => {
                        return Err(PhiCVMError::TypeError(String::from(
                            "Invalid types for less than",
                        )));
                    }
                }
            }
            PhiCInstruction::Lte => {
                let left = thread.stack.pop()?;
                let right = thread.stack.pop()?;
                match (left.type_decl.clone(), right.type_decl) {
                    (
                        PhiCIRType::Float32 | PhiCIRType::Float64,
                        PhiCIRType::Float32 | PhiCIRType::Float64,
                    ) => {
                        let value = thread.builder.ins().fcmp(
                            FloatCC::LessThanOrEqual,
                            left.value,
                            right.value,
                        );
                        thread.stack.push(PhiCIRValue::new(PhiCIRType::Bool, value));
                    }
                    (
                        PhiCIRType::Int8
                        | PhiCIRType::Int16
                        | PhiCIRType::Int32
                        | PhiCIRType::Int64,
                        PhiCIRType::Int8
                        | PhiCIRType::Int16
                        | PhiCIRType::Int32
                        | PhiCIRType::Int64,
                    ) => {
                        let value = thread.builder.ins().icmp(
                            IntCC::SignedLessThanOrEqual,
                            left.value,
                            right.value,
                        );
                        thread.stack.push(PhiCIRValue::new(PhiCIRType::Bool, value));
                    }
                    _ => {
                        return Err(PhiCVMError::TypeError(String::from(
                            "Invalid types for less than or equal to",
                        )));
                    }
                }
            }
            PhiCInstruction::Eq => {
                let left = thread.stack.pop()?;
                let right = thread.stack.pop()?;
                match (left.type_decl.clone(), right.type_decl.clone()) {
                    (
                        PhiCIRType::Float32 | PhiCIRType::Float64,
                        PhiCIRType::Float32 | PhiCIRType::Float64,
                    ) => {
                        let value =
                            thread
                                .builder
                                .ins()
                                .fcmp(FloatCC::Equal, left.value, right.value);
                        thread.stack.push(PhiCIRValue::new(PhiCIRType::Bool, value));
                    }
                    _ => {
                        if !left.type_decl.is(vm,&right.type_decl)? {
                            return Err(PhiCVMError::TypeError(String::from(
                                "Invalid types for equal",
                            )));
                        }
                        let value =
                            thread
                                .builder
                                .ins()
                                .icmp(IntCC::Equal, left.value, right.value);
                        thread.stack.push(PhiCIRValue::new(PhiCIRType::Bool, value));
                    }
                }
            }
            PhiCInstruction::Neq => {
                let left = thread.stack.pop()?;
                let right = thread.stack.pop()?;
                match (left.type_decl.clone(), right.type_decl.clone()) {
                    (
                        PhiCIRType::Float32 | PhiCIRType::Float64,
                        PhiCIRType::Float32 | PhiCIRType::Float64,
                    ) => {
                        let value =
                            thread
                                .builder
                                .ins()
                                .fcmp(FloatCC::NotEqual, left.value, right.value);
                        thread.stack.push(PhiCIRValue::new(PhiCIRType::Bool, value));
                    }
                    _ => {
                        if !left.type_decl.is(vm,&right.type_decl)? {
                            return Err(PhiCVMError::TypeError(String::from(
                                "Invalid types for not equal",
                            )));
                        }
                        let value =
                            thread
                                .builder
                                .ins()
                                .icmp(IntCC::NotEqual, left.value, right.value);
                        thread.stack.push(PhiCIRValue::new(PhiCIRType::Bool, value));
                    }
                }
            }
            PhiCInstruction::And => {
                let left = thread.stack.pop()?;
                let right = thread.stack.pop()?;
                if !left.type_decl.is(vm,&right.type_decl)? {
                    return Err(PhiCVMError::TypeError(String::from(
                        "Invalid types for and",
                    )));
                }
                let value = thread.builder.ins().band(left.value, right.value);
                thread.stack.push(PhiCIRValue::new(left.type_decl, value));
            }
            PhiCInstruction::Or => {
                let left = thread.stack.pop()?;
                let right = thread.stack.pop()?;
                if !left.type_decl.is(vm,&right.type_decl)? {
                    return Err(PhiCVMError::TypeError(String::from("Invalid types for or")));
                }
                let value = thread.builder.ins().bor(left.value, right.value);
                thread.stack.push(PhiCIRValue::new(left.type_decl, value));
            }
            PhiCInstruction::Xor => {
                let left = thread.stack.pop()?;
                let right = thread.stack.pop()?;
                let value = thread.builder.ins().bxor(left.value, right.value);
                if !left.type_decl.is(vm,&right.type_decl)? {
                    return Err(PhiCVMError::TypeError(String::from(
                        "Invalid types for xor",
                    )));
                }
                thread.stack.push(PhiCIRValue::new(left.type_decl, value));
            }
            PhiCInstruction::Shl => {
                let left = thread.stack.pop()?;
                let right = thread.stack.pop()?;
                if !left.type_decl.is(vm,&right.type_decl)? {
                    return Err(PhiCVMError::TypeError(String::from(
                        "Invalid types for shift left",
                    )));
                }
                let value = thread.builder.ins().ishl(left.value, right.value);
                thread.stack.push(PhiCIRValue::new(left.type_decl, value));
            }
            PhiCInstruction::Shr => {
                let left = thread.stack.pop()?;
                let right = thread.stack.pop()?;
                if !left.type_decl.is(vm,&right.type_decl)? {
                    return Err(PhiCVMError::TypeError(String::from(
                        "Invalid types for shift right",
                    )));
                }
                let value = thread.builder.ins().sshr(left.value, right.value);
                thread.stack.push(PhiCIRValue::new(left.type_decl, value));
            }
            PhiCInstruction::Not => {
                let arg = thread.stack.pop()?;
                let value = thread.builder.ins().bnot(arg.value);
                thread.stack.push(PhiCIRValue::new(arg.type_decl, value));
            }
            PhiCInstruction::Select => {
                let condition = thread.stack.pop()?;
                let left = thread.stack.pop()?;
                let right = thread.stack.pop()?;
                if !condition.type_decl.is(vm,&PhiCIRType::Bool)? {
                    return Err(PhiCVMError::TypeError(String::from(
                        "Condition must be a boolean",
                    )));
                }
                if !left.type_decl.is(vm,&right.type_decl)? {
                    return Err(PhiCVMError::TypeError(String::from(
                        "Invalid types for select",
                    )));
                }
                let value = thread
                    .builder
                    .ins()
                    .select(condition.value, left.value, right.value);
                thread.stack.push(PhiCIRValue::new(left.type_decl, value));
            }
        }
        Ok(())
    }
}
