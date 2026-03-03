use crate::vm::mem::phic_var::PhiCIRVar;
use crate::vm::phic_functions::call_phi_in_bounds;
use crate::vm::phic_module::PhiCModule;
use crate::vm::phic_thread::PhiCThread;
use crate::vm::phic_vm_error::PhiCVMError;
use crate::vm::types::phic_type::PhiCIRType;
use crate::vm::types::phic_value::PhiCIRValue;
use cranelift::prelude::types::{I8, I16, I32, I64};
use cranelift::prelude::{
    FloatCC, InstBuilder, IntCC, MemFlags, StackSlotData, StackSlotKind, TrapCode, Value,
};
use cranelift_jit::JITModule;
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub enum PhiCInstruction<'a> {
    Push(PhiCIRType<'a>, Value),
    PushBool(bool),
    PushChar(char),
    PushFloat32(f32),
    PushFloat64(f64),
    PushInt8(i64),
    PushInt16(i64),
    PushInt32(i64),
    PushInt64(i64),

    Var(Option<PhiCIRType<'a>>, &'a str, bool),
    Get(&'a str),
    GetRef(&'a str),
    Set(&'a str),
    Move(&'a str),
    GetPtr,
    SetPtr,
    GetArray,
    SetArray,
    New(PhiCIRType<'a>, i64),
    NewWith,
    NewSlice,
    NextScope,
    PrevScope,

    Return,
    Exit,
    Throw(&'a str),
    Label(&'a str),
    Jump(&'a str),
    Branch(&'a str, &'a str),
    Call(&'a str),

    As(PhiCIRType<'a>),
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
impl<'a> PhiCInstruction<'a> {
    pub fn execute(
        &self,
        vm: &PhiCModule<'a>,
        jit: &mut JITModule,
        thread: &mut PhiCThread<'a>,
    ) -> Result<(), PhiCVMError> {
        match self {
            PhiCInstruction::Push(type_decl, value) => {
                thread
                    .stack
                    .push(PhiCIRValue::new(type_decl.clone(), *value));
            }
            PhiCInstruction::PushBool(b) => {
                let value = thread.builder.ins().iconst(I8, *b as i64);
                thread.stack.push(PhiCIRValue::new(PhiCIRType::Bool, value));
            }
            PhiCInstruction::PushChar(c) => {
                let value = thread.builder.ins().iconst(I16, *c as i64);
                thread.stack.push(PhiCIRValue::new(PhiCIRType::Char, value));
            }
            PhiCInstruction::PushFloat32(f) => {
                let value = thread.builder.ins().f32const(*f);
                thread
                    .stack
                    .push(PhiCIRValue::new(PhiCIRType::Float32, value));
            }
            PhiCInstruction::PushFloat64(f) => {
                let value = thread.builder.ins().f64const(*f);
                thread
                    .stack
                    .push(PhiCIRValue::new(PhiCIRType::Float64, value));
            }
            PhiCInstruction::PushInt8(i) => {
                let value = thread.builder.ins().iconst(I8, *i);
                thread.stack.push(PhiCIRValue::new(PhiCIRType::Int8, value));
            }
            PhiCInstruction::PushInt16(i) => {
                let value = thread.builder.ins().iconst(I16, *i);
                thread
                    .stack
                    .push(PhiCIRValue::new(PhiCIRType::Int16, value));
            }
            PhiCInstruction::PushInt32(i) => {
                let value = thread.builder.ins().iconst(I32, *i);
                thread
                    .stack
                    .push(PhiCIRValue::new(PhiCIRType::Int32, value));
            }
            PhiCInstruction::PushInt64(i) => {
                let value = thread.builder.ins().iconst(I64, *i);
                thread
                    .stack
                    .push(PhiCIRValue::new(PhiCIRType::Int64, value));
            }
            PhiCInstruction::Var(type_decl, name, mutable) => match type_decl {
                Some(type_decl) => {
                    let mutability = if *mutable { Some(false) } else { None };
                    let slot = thread.builder.create_sized_stack_slot(StackSlotData::new(
                        StackSlotKind::ExplicitSlot,
                        type_decl.layout().size(),
                        1,
                    ));
                    let var = PhiCIRVar::new(type_decl.clone(), Some(slot), mutability)?;
                    thread.vars.last_mut().unwrap().insert(*name, var);
                }
                None => {
                    let value = thread.stack.pop()?;
                    let initialized = match value.type_decl.clone() {
                        PhiCIRType::Ref(_, target) => {
                            let target_var = thread.get_var(target)?;
                            target_var.mutability
                        }
                        _ => {
                            if *mutable {
                                Some(true)
                            } else {
                                None
                            }
                        }
                    };
                    let slot = if let Some(slot) = value.slot {
                        slot
                    } else {
                        thread.builder.create_sized_stack_slot(StackSlotData::new(
                            StackSlotKind::ExplicitSlot,
                            value.type_decl.layout().size(),
                            1,
                        ))
                    };
                    let var = PhiCIRVar::new(value.type_decl.clone(), Some(slot), initialized)?;
                    thread
                        .builder
                        .ins()
                        .stack_store(value.value, var.slot.unwrap(), 0);
                    thread.vars.last_mut().unwrap().insert(*name, var);
                }
            },
            PhiCInstruction::Get(name) => {
                let var = thread.get_var(name)?;
                if let Some(false) = var.mutability {
                    return Err(PhiCVMError::InvalidIdentifier(format!(
                        "Variable '{}' is unassigned",
                        name
                    )));
                }
                if var.slot.is_none() {
                    return Err(PhiCVMError::InvalidIdentifier(format!(
                        "Variable '{}' is uninitialized",
                        name
                    )));
                }
                match var.type_decl.clone() {
                    PhiCIRType::Ref(type_decl, _) => {
                        let ptr = thread.builder.ins().stack_load(I64, var.slot.unwrap(), 0);
                        let value = thread.builder.ins().load(
                            type_decl.layout().raw(),
                            MemFlags::new(),
                            ptr,
                            0,
                        );
                        thread.stack.push(PhiCIRValue::new(*type_decl, value));
                    }
                    _ => {
                        let value = thread.builder.ins().stack_load(
                            var.type_decl.layout().raw(),
                            var.slot.unwrap(),
                            0,
                        );
                        thread
                            .stack
                            .push(PhiCIRValue::new(var.type_decl.clone(), value));
                    }
                }
            }
            PhiCInstruction::GetRef(name) => {
                let var = thread.get_var(name)?;
                if var.slot.is_none() {
                    return Err(PhiCVMError::InvalidIdentifier(format!(
                        "Variable '{}' is uninitialized",
                        name
                    )));
                }
                let value = thread.builder.ins().stack_addr(I64, var.slot.unwrap(), 0);
                thread.stack.push(PhiCIRValue::new(
                    PhiCIRType::Ref(Box::new(var.type_decl.clone()), name),
                    value,
                ));
            }
            PhiCInstruction::Set(name) => {
                let var = thread.get_var(name)?;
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
                        if !type_decl.is(&value.type_decl) {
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
                        let var = thread.get_var_mut(name)?;
                        var.mutability = Some(true);
                    }
                    _ => {
                        if !var.type_decl.is(&value.type_decl) {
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
                        let var = thread.get_var_mut(name)?;
                        var.mutability = Some(true);
                    }
                }
            }
            PhiCInstruction::Move(name) => {
                let value = PhiCIRValue::from_var(thread, name)?;
                thread.stack.push(value);
            }
            PhiCInstruction::GetPtr => {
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
            PhiCInstruction::SetPtr => {
                let ptr = thread.stack.pop()?;
                let value = thread.stack.pop()?;
                match ptr.type_decl.clone() {
                    PhiCIRType::Ptr(ptr_type) => {
                        if !ptr_type.is(&value.type_decl) {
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
            PhiCInstruction::GetArray => {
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
                    PhiCIRType::Slice(type_decl) => {
                        let slice_ptr = thread.builder.ins().load(
                            I64,
                            MemFlags::new(),
                            ptr.value,
                            0,
                        );
                        let slice_len = thread.builder.ins().load(
                            I64,
                            MemFlags::new(),
                            ptr.value,
                            8,
                        );
                        call_phi_in_bounds(jit, &mut thread.builder, index.value, slice_len);
                        let offset = thread
                            .builder
                            .ins()
                            .imul_imm(index.value, type_decl.layout().size() as i64);
                        let addr = thread.builder.ins().iadd(slice_ptr, offset);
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

                    _ => {}
                }
            }
            PhiCInstruction::SetArray => {
                let ptr = thread.stack.pop()?;
                let value = thread.stack.pop()?;
                let index = thread.stack.pop()?;
                match ptr.type_decl.clone() {
                    PhiCIRType::Array(ptr_type, len) => {
                        let length = thread.builder.ins().iconst(I64, len as i64);
                        call_phi_in_bounds(jit, &mut thread.builder, index.value, length);
                        if !ptr_type.is(&value.type_decl) {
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
                    PhiCIRType::Slice(name) => {
                        let slice_ptr = thread.builder.ins().load(
                            I64,
                            MemFlags::new(),
                            ptr.value,
                            0,
                        );
                        let slice_len = thread.builder.ins().load(
                            I64,
                            MemFlags::new(),
                            ptr.value,
                            8,
                        );
                        call_phi_in_bounds(jit, &mut thread.builder, index.value, slice_len);
                        let offset = thread
                            .builder
                            .ins()
                            .imul_imm(index.value, name.layout().size() as i64);
                        let addr = thread.builder.ins().iadd(slice_ptr, offset);
                        thread
                            .builder
                            .ins()
                            .store(MemFlags::new(), value.value, addr, 0);
                        
                    }

                    _ => {}
                }
            }
            PhiCInstruction::New(type_decl, length) => {
                let slot = thread.builder.create_sized_stack_slot(StackSlotData::new(
                    StackSlotKind::ExplicitSlot,
                    type_decl.layout().size() * *length as u32,
                    1,
                ));
                let addr = thread.builder.ins().stack_addr(I64, slot, 0);
                thread.stack.push(PhiCIRValue::new(
                    PhiCIRType::Ptr(Box::new(type_decl.clone())),
                    addr,
                ));
            }
            PhiCInstruction::NewWith => {
                if thread.stack.values.len() > 1 {
                    let mut values = vec![];
                    for _ in 0..thread.stack.values.len() {
                        let value = thread.stack.pop()?;
                        values.push(value);
                    }
                    let type_decl = values[0].type_decl.clone();
                    for i in 1..values.len() {
                        if !type_decl.is(&values[i].type_decl) {
                            return Err(PhiCVMError::TypeError(format!(
                                "Type '{}' is not assignable to type '{}'",
                                values[i].type_decl.to_string(),
                                type_decl.to_string()
                            )));
                        }
                    }
                    let slot = thread.builder.create_sized_stack_slot(StackSlotData::new(
                        StackSlotKind::ExplicitSlot,
                        type_decl.layout().size() * values.len() as u32,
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
                        PhiCIRType::Array(Box::new(type_decl.clone()), values.len()),
                        addr,
                    ));
                } else {
                    let value = thread.stack.pop()?;
                    let slot = thread.builder.create_sized_stack_slot(StackSlotData::new(
                        StackSlotKind::ExplicitSlot,
                        value.type_decl.layout().size(),
                        1,
                    ));
                    thread.builder.ins().stack_store(value.value, slot, 0);
                    let addr = thread.builder.ins().stack_addr(I64, slot, 0);
                    thread.stack.push(PhiCIRValue::new(
                        PhiCIRType::Ptr(Box::new(value.type_decl.clone())),
                        addr,
                    ));
                }
            }
            PhiCInstruction::NewSlice => {
                let mut values = vec![];
                for _ in 0..thread.stack.values.len() {
                    let value = thread.stack.pop()?;
                    values.push(value);
                }
                let type_decl = values[0].type_decl.clone();
                for i in 1..values.len() {
                    if !type_decl.is(&values[i].type_decl) {
                        return Err(PhiCVMError::TypeError(format!(
                            "Type '{}' is not assignable to type '{}'",
                            values[i].type_decl.to_string(),
                            type_decl.to_string()
                        )));
                    }
                }
                let array_slot = thread.builder.create_sized_stack_slot(StackSlotData::new(
                    StackSlotKind::ExplicitSlot,
                    type_decl.layout().size() * values.len() as u32,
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
            PhiCInstruction::NextScope => {
                thread.vars.push(HashMap::new());
            }
            PhiCInstruction::PrevScope => {
                thread.vars.pop();
            }
            PhiCInstruction::Return => {
                let mut values = vec![];
                for i in 0..thread.stack.values.len() {
                    let value = thread.stack.pop()?;
                    if !thread.return_types[i].is(&value.type_decl) {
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
                let block = thread.get_or_create_label(name);
                thread.builder.switch_to_block(block);
            }
            PhiCInstruction::Jump(name) => {
                let block = thread.get_or_create_label(name);
                thread.builder.ins().jump(block, &[]);
            }
            PhiCInstruction::Branch(then, else_) => {
                let value = thread.stack.pop()?;
                if !value.type_decl.is(&PhiCIRType::Bool) {
                    return Err(PhiCVMError::TypeError(String::from(
                        "Condition must be boolean",
                    )));
                }
                let then_block = thread.get_or_create_label(then);
                let else_block = thread.get_or_create_label(else_);
                thread
                    .builder
                    .ins()
                    .brif(value.value, then_block, &[], else_block, &[]);
            }
            PhiCInstruction::Call(name) => {
                let reference = thread.get_func_call(vm, jit, *name)?;
                let values = thread
                    .stack
                    .values
                    .iter()
                    .map(|v| v.value)
                    .collect::<Vec<_>>();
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
            }
            PhiCInstruction::As(type_decl) => {
                let value = thread.stack.pop()?;
                if type_decl.layout() != value.type_decl.layout() {
                    return Err(PhiCVMError::InvalidState(format!(
                        "Cannot reinterpret type '{}' as type '{}'; they have distinct layouts",
                        value.type_decl.to_string(),
                        type_decl.to_string()
                    )));
                }
                thread
                    .stack
                    .push(PhiCIRValue::new(type_decl.clone(), value.value));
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
                        | PhiCIRType::Int64,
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
                        if !left.type_decl.is(&right.type_decl) {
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
                        if !left.type_decl.is(&right.type_decl) {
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
                if !left.type_decl.is(&right.type_decl) {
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
                if !left.type_decl.is(&right.type_decl) {
                    return Err(PhiCVMError::TypeError(String::from("Invalid types for or")));
                }
                let value = thread.builder.ins().bor(left.value, right.value);
                thread.stack.push(PhiCIRValue::new(left.type_decl, value));
            }
            PhiCInstruction::Xor => {
                let left = thread.stack.pop()?;
                let right = thread.stack.pop()?;
                let value = thread.builder.ins().bxor(left.value, right.value);
                if !left.type_decl.is(&right.type_decl) {
                    return Err(PhiCVMError::TypeError(String::from(
                        "Invalid types for xor",
                    )));
                }
                thread.stack.push(PhiCIRValue::new(left.type_decl, value));
            }
            PhiCInstruction::Shl => {
                let left = thread.stack.pop()?;
                let right = thread.stack.pop()?;
                if !left.type_decl.is(&right.type_decl) {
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
                if !left.type_decl.is(&right.type_decl) {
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
                if !condition.type_decl.is(&PhiCIRType::Bool) {
                    return Err(PhiCVMError::TypeError(String::from(
                        "Condition must be a boolean",
                    )));
                }
                if !left.type_decl.is(&right.type_decl) {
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
