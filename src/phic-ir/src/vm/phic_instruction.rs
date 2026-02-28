use std::collections::HashMap;

use crate::vm::mem::phic_var::PhiCIRVar;
use crate::vm::phic_functions::{call_phi_alloc, call_phi_dealloc};
use crate::vm::phic_thread::PhiCThread;
use crate::vm::phic_vm::PhiCVM;
use crate::vm::phic_vm_error::PhiCVMError;
use crate::vm::types::phic_type::PhiCIRType;
use crate::vm::types::phic_value::PhiCIRValue;
use cranelift::prelude::types::{I8, I16, I32, I64};
use cranelift::prelude::{FloatCC, InstBuilder, IntCC, MemFlags, TrapCode, Value};
use cranelift_jit::JITModule;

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

    Var(Option<PhiCIRType<'a>>, &'a str),
    Get(&'a str),
    GetRef(&'a str),
    Set(&'a str),
    Load,
    Store,
    Alloc(PhiCIRType<'a>, i64),
    Delete(&'a str),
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
        vm: &PhiCVM<'a>,
        module: &mut JITModule,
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
            PhiCInstruction::Var(type_decl, name) => match type_decl {
                Some(type_decl) => {
                    let var = PhiCIRVar::new(type_decl.clone(), thread, Some(false))?;
                    thread.vars.last_mut().unwrap().insert(*name, var);
                }
                None => {
                    let value = thread.stack.pop()?;
                    let initialized = match value.type_decl.clone() {
                        PhiCIRType::Ref(_, target) => {
                            let target_var = thread.get_var(target)?;
                            target_var.mutability
                        }
                        _ => Some(true),
                    };
                    let var = PhiCIRVar::new(value.type_decl.clone(), thread, initialized)?;
                    thread.builder.ins().stack_store(value.value, var.slot, 0);
                    thread.vars.last_mut().unwrap().insert(*name, var);
                }
            },
            PhiCInstruction::Get(name) => {
                let var = thread.get_var(name)?;
                match var.type_decl.clone() {
                    PhiCIRType::Ref(type_decl, _) => {
                        let ptr = thread.builder.ins().stack_load(I64, var.slot, 0);
                        let value = thread.builder.ins().load(
                            type_decl.layout().raw(),
                            MemFlags::new(),
                            ptr,
                            0,
                        );
                        thread.stack.push(PhiCIRValue::new(*type_decl, value));
                    }
                    _ => {
                        let value = thread.builder.ins().stack_load(var.type_decl.layout().raw(), var.slot, 0);
                        thread
                            .stack
                            .push(PhiCIRValue::new(var.type_decl.clone(), value));
                    }
                }
            }
            PhiCInstruction::GetRef(name) => {
                let var = thread.get_var(name)?;
                let value = thread.builder.ins().stack_addr(I64, var.slot, 0);
                thread.stack.push(PhiCIRValue::new(
                    PhiCIRType::Ref(Box::new(var.type_decl.clone()), name),
                    value,
                ));
            }
            PhiCInstruction::Set(name) => {
                let var = thread.get_var(name)?;
                let value = thread.stack.pop()?;
                match var.type_decl.clone() {
                    PhiCIRType::Ref(_, _) => {
                        let ptr = thread.builder.ins().stack_load(I64, var.slot, 0);
                        thread
                            .builder
                            .ins()
                            .store(MemFlags::new(), value.value, ptr, 0);
                        let var = thread.get_var_mut(name)?;
                        var.mutability = Some(true);
                    }
                    _ => {
                        thread.builder.ins().stack_store(value.value, var.slot, 0);
                        let var = thread.get_var_mut(name)?;
                        var.mutability = Some(true);
                    }
                }
            }
            PhiCInstruction::Load => {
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
            PhiCInstruction::Store => {
                let ptr = thread.stack.pop()?;
                let value = thread.stack.pop()?;
                match ptr.type_decl.clone() {
                    PhiCIRType::Ptr(_) => {
                        thread
                            .builder
                            .ins()
                            .store(MemFlags::new(), value.value, ptr.value, 0);
                    }
                    _ => {}
                }
            }
            PhiCInstruction::Alloc(type_decl, length) => {
                let size = type_decl.layout().size() * (*length as u32);
                let size_value = thread.builder.ins().iconst(I64, size as i64);
                let ptr = call_phi_alloc(vm, module, &mut thread.builder, size_value);
                thread.stack.push(PhiCIRValue::new(
                    PhiCIRType::Ptr(Box::new(type_decl.clone())),
                    ptr,
                ));
            }
            PhiCInstruction::Delete(name) => {
                let var = thread.vars.last_mut().unwrap().remove(name).ok_or(
                    PhiCVMError::InvalidIdentifier(format!("Variable '{}' not found", name)),
                )?;
                match var.type_decl.clone() {
                    PhiCIRType::Ptr(_) => {
                        let ptr = thread.builder.ins().stack_load(I64, var.slot, 0);
                        call_phi_dealloc(vm, module, &mut thread.builder, ptr);
                    }
                    _ => {}
                }
            }
            PhiCInstruction::NextScope => {
                thread.vars.push(HashMap::new());
            }
            PhiCInstruction::PrevScope => {
                let scope = thread.vars.pop().unwrap();
                for (name, var) in scope.clone() {
                    match var.type_decl.clone() {
                        PhiCIRType::Ref(_, _) => {
                            if let Some(mutability) = var.mutability && !mutability {
                                return Err(PhiCVMError::InvalidState(format!(
                                    "Reference variable '{}' did not initialize target",
                                    name
                                )));
                            }
                        }
                        PhiCIRType::Ptr(_) => {
                            let ptr = thread.builder.ins().stack_load(I64, var.slot, 0);
                            call_phi_dealloc(vm, module, &mut thread.builder, ptr);
                        }
                        _ => {}
                    }
                }
            }
            PhiCInstruction::Return => {
                let mut values = vec![];
                for i in 0..thread.stack.values.len(){
                    let value = thread.stack.pop()?;
                    if !thread.return_types[i].is(&value.type_decl){
                        return Err(PhiCVMError::TypeError(format!("Return value {} is not assignable to return type '{}'", i, thread.return_types[i].to_string())));
                    }
                    values.push(value.value);
                }
                thread.builder.ins().return_(values.as_slice());
            }
            PhiCInstruction::Exit => {
                thread.builder.ins().trap(TrapCode::unwrap_user(1));
            }
            PhiCInstruction::Throw(name) => {
                return Err(PhiCVMError::RuntimeError(name.to_string()))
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
                    return Err(PhiCVMError::TypeError(String::from("Condition must be boolean")));
                }
                let then_block = thread.get_or_create_label(then);
                let else_block = thread.get_or_create_label(else_);
                thread
                    .builder
                    .ins()
                    .brif(value.value, then_block, &[], else_block, &[]);
            }
            PhiCInstruction::Call(name) => {
                let reference = thread.get_func_call(vm, module, *name)?;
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
                if type_decl.layout()!=value.type_decl.layout(){
                    return Err(PhiCVMError::InvalidState(format!("Cannot reinterpret type '{}' as type '{}'; they have distinct layouts",value.type_decl.to_string(),type_decl.to_string())));
                }
                thread.stack.push(PhiCIRValue::new(type_decl.clone(), value.value));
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
                        return Err(PhiCVMError::TypeError(String::from("Invalid types for addition")));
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
                        return Err(PhiCVMError::TypeError(String::from("Invalid types for subtraction")));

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
                        return Err(PhiCVMError::TypeError(String::from("Invalid types for multiplication")));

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
                        return Err(PhiCVMError::TypeError(String::from("Invalid types for division")));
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
                        return Err(PhiCVMError::TypeError(String::from("Invalid types for remainder")));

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
                        return Err(PhiCVMError::TypeError(String::from("Invalid types for greater than")));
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
                        return Err(PhiCVMError::TypeError(String::from("Invalid types for greater than or equal to")));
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
                        return Err(PhiCVMError::TypeError(String::from("Invalid types for less than")));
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
                        return Err(PhiCVMError::TypeError(String::from("Invalid types for less than or equal to")));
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
                            return Err(PhiCVMError::TypeError(String::from("Invalid types for equal")));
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
                            return Err(PhiCVMError::TypeError(String::from("Invalid types for not equal")));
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
                    return Err(PhiCVMError::TypeError(String::from("Invalid types for and")));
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
                    return Err(PhiCVMError::TypeError(String::from("Invalid types for xor")));
                }
                thread.stack.push(PhiCIRValue::new(left.type_decl, value));
            }
            PhiCInstruction::Shl => {
                let left = thread.stack.pop()?;
                let right = thread.stack.pop()?;
                if !left.type_decl.is(&right.type_decl) {
                    return Err(PhiCVMError::TypeError(String::from("Invalid types for shift left")));
                }
                let value = thread.builder.ins().ishl(left.value, right.value);
                thread.stack.push(PhiCIRValue::new(left.type_decl, value));
            }
            PhiCInstruction::Shr => {
                let left = thread.stack.pop()?;
                let right = thread.stack.pop()?;
                if !left.type_decl.is(&right.type_decl) {
                    return Err(PhiCVMError::TypeError(String::from("Invalid types for shift right")));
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
                    return Err(PhiCVMError::TypeError(String::from("Condition must be a boolean")));
                }
                if !left.type_decl.is(&right.type_decl) {
                    return Err(PhiCVMError::TypeError(String::from("Invalid types for select")));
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
