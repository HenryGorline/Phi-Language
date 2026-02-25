use crate::types::phic_type_decl::PhiCTypeDecl;
use crate::types::phic_value::PhiCValue;
use crate::vm::ir::phic_identifier::PhiCIdentifier;
use crate::vm::mem::phic_register::PhiCRegister;
use crate::vm::mem::phic_slot::PhiCSlot;
use crate::vm::phic_functions::{call_phi_alloc, call_phi_dealloc};
use crate::vm::phic_thread::PhiCThread;
use crate::vm::phic_vm::PhiCVM;
use crate::vm::phic_vm_error::PhiCVMError;
use cranelift::prelude::types::{I8, I16, I32, I64};
use cranelift::prelude::{FloatCC, InstBuilder, IntCC, MemFlags, Value};
use cranelift_jit::JITModule;

#[derive(Clone, Debug, PartialEq)]
pub enum PhiCInstruction<'a> {
    Reg(PhiCIdentifier<'a>),
    Push(PhiCIdentifier<'a>, PhiCTypeDecl, Value),
    PushBool(PhiCIdentifier<'a>, bool),
    PushChar(PhiCIdentifier<'a>, char),
    PushFloat32(PhiCIdentifier<'a>, f32),
    PushFloat64(PhiCIdentifier<'a>, f64),
    PushInt8(PhiCIdentifier<'a>, i64),
    PushInt16(PhiCIdentifier<'a>, i64),
    PushInt32(PhiCIdentifier<'a>, i64),
    PushInt64(PhiCIdentifier<'a>, i64),
    Mov(PhiCIdentifier<'a>, PhiCIdentifier<'a>),

    Var(PhiCIdentifier<'a>, PhiCIdentifier<'a>),
    Get(PhiCIdentifier<'a>, PhiCIdentifier<'a>),
    Addr(PhiCIdentifier<'a>, PhiCIdentifier<'a>),
    Set(PhiCIdentifier<'a>, PhiCIdentifier<'a>),

    Load(PhiCIdentifier<'a>),
    Store(PhiCIdentifier<'a>),
    Alloc(PhiCIdentifier<'a>,PhiCTypeDecl,i64),
    Free(PhiCIdentifier<'a>),

    Return(PhiCIdentifier<'a>),
    Label(PhiCIdentifier<'a>),
    Jump(PhiCIdentifier<'a>),
    Branch(PhiCIdentifier<'a>, PhiCIdentifier<'a>, PhiCIdentifier<'a>),
    Call(PhiCIdentifier<'a>, PhiCIdentifier<'a>),

    Add(PhiCIdentifier<'a>),
    Sub(PhiCIdentifier<'a>),
    Mul(PhiCIdentifier<'a>),
    Div(PhiCIdentifier<'a>),
    Rem(PhiCIdentifier<'a>),

    Gt(PhiCIdentifier<'a>),
    Gte(PhiCIdentifier<'a>),
    Lt(PhiCIdentifier<'a>),
    Lte(PhiCIdentifier<'a>),
    Eq(PhiCIdentifier<'a>),
    Neq(PhiCIdentifier<'a>),

    And(PhiCIdentifier<'a>),
    Or(PhiCIdentifier<'a>),
    Xor(PhiCIdentifier<'a>),
    Shl(PhiCIdentifier<'a>),
    Shr(PhiCIdentifier<'a>),
    Not(PhiCIdentifier<'a>),
    Select(PhiCIdentifier<'a>)
}
impl<'a> PhiCInstruction<'a> {
    pub fn execute(
        &self,
        vm: &PhiCVM,
        module: &mut JITModule,
        thread: &mut PhiCThread<'a>,
    ) -> Result<(), PhiCVMError> {
        match self {
            PhiCInstruction::Reg(name) => {
                let register = PhiCRegister::new();
                thread.registers.insert(name.clone(), register.clone());
            }
            PhiCInstruction::Push(name, type_decl, value) => {
                let register = thread
                    .registers
                    .get_mut(name)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                register.push(PhiCValue::new(type_decl.clone(), *value));
            }
            PhiCInstruction::PushBool(name, b) => {
                let register = thread
                    .registers
                    .get_mut(name)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let value = thread.builder.ins().iconst(I8, *b as i64);
                register.push(PhiCValue::new(PhiCTypeDecl::Bool, value));
            }
            PhiCInstruction::PushChar(name, c) => {
                let register = thread
                    .registers
                    .get_mut(name)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let value = thread.builder.ins().iconst(I16, *c as i64);
                register.push(PhiCValue::new(PhiCTypeDecl::Char, value));
            }
            PhiCInstruction::PushFloat32(name, f) => {
                let register = thread
                    .registers
                    .get_mut(name)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let value = thread.builder.ins().f32const(*f);
                register.push(PhiCValue::new(PhiCTypeDecl::Float32, value));
            }
            PhiCInstruction::PushFloat64(name, f) => {
                let register = thread
                    .registers
                    .get_mut(name)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let value = thread.builder.ins().f64const(*f);
                register.push(PhiCValue::new(PhiCTypeDecl::Float64, value));
            }
            PhiCInstruction::PushInt8(name, i) => {
                let register = thread
                    .registers
                    .get_mut(name)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let value = thread.builder.ins().iconst(I8, *i);
                register.push(PhiCValue::new(PhiCTypeDecl::Int8, value));
            }
            PhiCInstruction::PushInt16(name, i) => {
                let register = thread
                    .registers
                    .get_mut(name)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let value = thread.builder.ins().iconst(I16, *i);
                register.push(PhiCValue::new(PhiCTypeDecl::Int16, value));
            }
            PhiCInstruction::PushInt32(name, i) => {
                let register = thread
                    .registers
                    .get_mut(name)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let value = thread.builder.ins().iconst(I32, *i);
                register.push(PhiCValue::new(PhiCTypeDecl::Int32, value));
            }
            PhiCInstruction::PushInt64(name, i) => {
                let register = thread
                    .registers
                    .get_mut(name)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let value = thread.builder.ins().iconst(I64, *i);
                register.push(PhiCValue::new(PhiCTypeDecl::Int64, value));
            }
            PhiCInstruction::Mov(input, output) => {
                let input_register = thread
                    .registers
                    .get_mut(input)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;

                let values = input_register.values.clone();
                input_register.clear();
                let output_register = thread
                    .registers
                    .get_mut(output)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                for value in values {
                    output_register.push(value.clone());
                }
            }
            PhiCInstruction::Var(slot_name, reg) => {
                let register = thread
                    .registers
                    .get_mut(reg)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let value = register.pop()?;
                let slot = PhiCSlot::new(value.type_decl.clone(), thread)?;
                thread.builder.ins().stack_store(value.value, slot.slot, 0);
                thread.slots.insert(*slot_name, slot);
            }
            PhiCInstruction::Get(slot, reg) => {
                let slot = thread
                    .slots
                    .get(slot)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let register = thread
                    .registers
                    .get_mut(reg)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let value =
                    thread
                        .builder
                        .ins()
                        .stack_load(slot.type_decl.layout().raw(), slot.slot, 0);
                register.push(PhiCValue::new(slot.type_decl.clone(), value));
            }
            PhiCInstruction::Addr(slot, reg) => {
                let slot = thread
                    .slots
                    .get(slot)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let register = thread
                    .registers
                    .get_mut(reg)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let value = thread.builder.ins().stack_addr(I64, slot.slot, 0);
                register.push(PhiCValue::new(
                    PhiCTypeDecl::Ptr(Box::new(slot.type_decl.clone())),
                    value,
                ));
            }
            PhiCInstruction::Set(slot, reg) => {
                let slot = thread
                    .slots
                    .get(slot)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let register = thread
                    .registers
                    .get_mut(reg)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let value = register.pop()?;
                thread.builder.ins().stack_store(value.value, slot.slot, 0);
            }
            PhiCInstruction::Load(reg) => {
                let register = thread
                    .registers
                    .get_mut(reg)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let ptr = register.pop()?;
                match ptr.type_decl.clone() {
                    PhiCTypeDecl::Ptr(type_decl) => {
                        let load = thread.builder.ins().load(
                            type_decl.layout().raw(),
                            MemFlags::new(),
                            ptr.value,
                            0,
                        );
                        register.push(PhiCValue::new(*type_decl.clone(), load));
                    }
                    _ => {}
                }
            }
            PhiCInstruction::Store(reg) => {
                let register = thread
                    .registers
                    .get_mut(reg)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let ptr = register.pop()?;
                let value = register.pop()?;
                match ptr.type_decl.clone() {
                    PhiCTypeDecl::Ptr(_) => {
                        thread.builder.ins().store(
                            MemFlags::new(),
                            value.value,
                            ptr.value,
                            0,
                        );
                    }
                    _ => {}
                }
            }
            PhiCInstruction::Alloc(reg,type_decl, length) => {
                let register = thread
                    .registers
                    .get_mut(reg)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let size = type_decl.layout().size() * (*length as u32);
                let size_value = thread.builder.ins().iconst(I64, size as i64);
                let ptr = call_phi_alloc(vm, module, &mut thread.builder, size_value);
                register.push(PhiCValue::new(PhiCTypeDecl::Ptr(Box::new(type_decl.clone())), ptr));
            }
            PhiCInstruction::Free(reg) => {
                let register = thread
                    .registers
                    .get_mut(reg)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let ptr = register.pop()?;
                call_phi_dealloc(vm, module, &mut thread.builder, ptr.value);
            }
            PhiCInstruction::Return(name) => {
                let register = thread
                    .registers
                    .get(name)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let values = register.values.iter().map(|v| v.value).collect::<Vec<_>>();
                thread.builder.ins().return_(values.as_slice());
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
            PhiCInstruction::Branch(mem, then, else_) => {
                let register = thread
                    .registers
                    .get_mut(mem)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let value = register.pop()?;
                let then_block = thread.labels.get(then).unwrap();
                let else_block = thread.labels.get(else_).unwrap();
                thread
                    .builder
                    .ins()
                    .brif(value.value, *then_block, &[], *else_block, &[]);
            }
            PhiCInstruction::Call(name, register) => {
                let reference = thread.get_func_call(vm, module, *name)?;
                let mut register = thread
                    .registers
                    .get_mut(register)
                    .ok_or(PhiCVMError::InvalidIdentifier)?
                    .clone();
                let values = register.values.iter().map(|v| v.value).collect::<Vec<_>>();
                let call = thread
                    .builder
                    .ins()
                    .call(reference.func_ref, values.as_slice());
                register.clear();
                let results = thread.builder.inst_results(call).to_vec();
                for (type_decl, value) in reference.return_types.iter().zip(results.iter()) {
                    register.push(PhiCValue::new(type_decl.clone(), *value));
                }
            }
            PhiCInstruction::Add(register) => {
                let register = thread
                    .registers
                    .get_mut(register)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let left = register.pop()?;
                let right = register.pop()?;
                match (left.type_decl.clone(), right.type_decl) {
                    (
                        PhiCTypeDecl::Float32 | PhiCTypeDecl::Float64,
                        PhiCTypeDecl::Float32 | PhiCTypeDecl::Float64,
                    ) => {
                        let value = thread.builder.ins().fadd(left.value, right.value);
                        register.push(PhiCValue::new(left.type_decl, value));
                    }
                    (
                        PhiCTypeDecl::Int8
                        | PhiCTypeDecl::Int16
                        | PhiCTypeDecl::Int32
                        | PhiCTypeDecl::Int64,
                        PhiCTypeDecl::Int8
                        | PhiCTypeDecl::Int16
                        | PhiCTypeDecl::Int32
                        | PhiCTypeDecl::Int64,
                    ) => {
                        let value = thread.builder.ins().iadd(left.value, right.value);
                        register.push(PhiCValue::new(left.type_decl, value));
                    }
                    _ => {}
                }
            }
            PhiCInstruction::Sub(register) => {
                let register = thread
                    .registers
                    .get_mut(register)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let left = register.pop()?;
                let right = register.pop()?;
                match (left.type_decl.clone(), right.type_decl) {
                    (
                        PhiCTypeDecl::Float32 | PhiCTypeDecl::Float64,
                        PhiCTypeDecl::Float32 | PhiCTypeDecl::Float64,
                    ) => {
                        let value = thread.builder.ins().fsub(left.value, right.value);
                        register.push(PhiCValue::new(left.type_decl, value));
                    }
                    (
                        PhiCTypeDecl::Int8
                        | PhiCTypeDecl::Int16
                        | PhiCTypeDecl::Int32
                        | PhiCTypeDecl::Int64,
                        PhiCTypeDecl::Int8
                        | PhiCTypeDecl::Int16
                        | PhiCTypeDecl::Int32
                        | PhiCTypeDecl::Int64,
                    ) => {
                        let value = thread.builder.ins().isub(left.value, right.value);
                        register.push(PhiCValue::new(left.type_decl, value));
                    }
                    _ => {}
                }
            }
            PhiCInstruction::Mul(register) => {
                let register = thread
                    .registers
                    .get_mut(register)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let left = register.pop()?;
                let right = register.pop()?;
                match (left.type_decl.clone(), right.type_decl) {
                    (
                        PhiCTypeDecl::Float32 | PhiCTypeDecl::Float64,
                        PhiCTypeDecl::Float32 | PhiCTypeDecl::Float64,
                    ) => {
                        let value = thread.builder.ins().fmul(left.value, right.value);
                        register.push(PhiCValue::new(left.type_decl, value));
                    }
                    (
                        PhiCTypeDecl::Int8
                        | PhiCTypeDecl::Int16
                        | PhiCTypeDecl::Int32
                        | PhiCTypeDecl::Int64,
                        PhiCTypeDecl::Int8
                        | PhiCTypeDecl::Int16
                        | PhiCTypeDecl::Int32
                        | PhiCTypeDecl::Int64,
                    ) => {
                        let value = thread.builder.ins().imul(left.value, right.value);
                        register.push(PhiCValue::new(left.type_decl, value));
                    }
                    _ => {}
                }
            }
            PhiCInstruction::Div(register) => {
                let register = thread
                    .registers
                    .get_mut(register)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let left = register.pop()?;
                let right = register.pop()?;
                match (left.type_decl.clone(), right.type_decl) {
                    (
                        PhiCTypeDecl::Float32 | PhiCTypeDecl::Float64,
                        PhiCTypeDecl::Float32 | PhiCTypeDecl::Float64,
                    ) => {
                        let value = thread.builder.ins().fdiv(left.value, right.value);
                        register.push(PhiCValue::new(left.type_decl, value));
                    }
                    (
                        PhiCTypeDecl::Int8
                        | PhiCTypeDecl::Int16
                        | PhiCTypeDecl::Int32
                        | PhiCTypeDecl::Int64,
                        PhiCTypeDecl::Int8
                        | PhiCTypeDecl::Int16
                        | PhiCTypeDecl::Int32
                        | PhiCTypeDecl::Int64,
                    ) => {
                        let value = thread.builder.ins().sdiv(left.value, right.value);
                        register.push(PhiCValue::new(left.type_decl, value));
                    }
                    _ => {}
                }
            }
            PhiCInstruction::Rem(register) => {
                let register = thread
                    .registers
                    .get_mut(register)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let left = register.pop()?;
                let right = register.pop()?;
                match (left.type_decl.clone(), right.type_decl) {
                    (
                        PhiCTypeDecl::Int8
                        | PhiCTypeDecl::Int16
                        | PhiCTypeDecl::Int32
                        | PhiCTypeDecl::Int64,
                        PhiCTypeDecl::Int8
                        | PhiCTypeDecl::Int16
                        | PhiCTypeDecl::Int32
                        | PhiCTypeDecl::Int64,
                    ) => {
                        let value = thread.builder.ins().srem(left.value, right.value);
                        register.push(PhiCValue::new(left.type_decl, value));
                    }
                    _ => {}
                }
            }
            PhiCInstruction::Gt(register) => {
                let register = thread
                    .registers
                    .get_mut(register)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let left = register.pop()?;
                let right = register.pop()?;
                match (left.type_decl.clone(), right.type_decl) {
                    (
                        PhiCTypeDecl::Float32 | PhiCTypeDecl::Float64,
                        PhiCTypeDecl::Float32 | PhiCTypeDecl::Float64,
                    ) => {
                        let value = thread.builder.ins().fcmp(
                            FloatCC::GreaterThan,
                            left.value,
                            right.value,
                        );
                        register.push(PhiCValue::new(PhiCTypeDecl::Bool, value));
                    }
                    (
                        PhiCTypeDecl::Int8
                        | PhiCTypeDecl::Int16
                        | PhiCTypeDecl::Int32
                        | PhiCTypeDecl::Int64,
                        PhiCTypeDecl::Int8
                        | PhiCTypeDecl::Int16
                        | PhiCTypeDecl::Int32
                        | PhiCTypeDecl::Int64,
                    ) => {
                        let value = thread.builder.ins().icmp(
                            IntCC::SignedGreaterThan,
                            left.value,
                            right.value,
                        );
                        register.push(PhiCValue::new(left.type_decl, value));
                    }
                    _ => {}
                }
            }
            PhiCInstruction::Gte(register) => {
                let register = thread
                    .registers
                    .get_mut(register)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let left = register.pop()?;
                let right = register.pop()?;
                match (left.type_decl.clone(), right.type_decl) {
                    (
                        PhiCTypeDecl::Float32 | PhiCTypeDecl::Float64,
                        PhiCTypeDecl::Float32 | PhiCTypeDecl::Float64,
                    ) => {
                        let value = thread.builder.ins().fcmp(
                            FloatCC::GreaterThanOrEqual,
                            left.value,
                            right.value,
                        );
                        register.push(PhiCValue::new(PhiCTypeDecl::Bool, value));
                    }
                    (
                        PhiCTypeDecl::Int8
                        | PhiCTypeDecl::Int16
                        | PhiCTypeDecl::Int32
                        | PhiCTypeDecl::Int64,
                        PhiCTypeDecl::Int8
                        | PhiCTypeDecl::Int16
                        | PhiCTypeDecl::Int32
                        | PhiCTypeDecl::Int64,
                    ) => {
                        let value = thread.builder.ins().icmp(
                            IntCC::SignedGreaterThanOrEqual,
                            left.value,
                            right.value,
                        );
                        register.push(PhiCValue::new(left.type_decl, value));
                    }
                    _ => {}
                }
            }
            PhiCInstruction::Lt(register) => {
                let register = thread
                    .registers
                    .get_mut(register)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let left = register.pop()?;
                let right = register.pop()?;
                match (left.type_decl.clone(), right.type_decl) {
                    (
                        PhiCTypeDecl::Float32 | PhiCTypeDecl::Float64,
                        PhiCTypeDecl::Float32 | PhiCTypeDecl::Float64,
                    ) => {
                        let value =
                            thread
                                .builder
                                .ins()
                                .fcmp(FloatCC::LessThan, left.value, right.value);
                        register.push(PhiCValue::new(PhiCTypeDecl::Bool, value));
                    }
                    (
                        PhiCTypeDecl::Int8
                        | PhiCTypeDecl::Int16
                        | PhiCTypeDecl::Int32
                        | PhiCTypeDecl::Int64,
                        PhiCTypeDecl::Int8
                        | PhiCTypeDecl::Int16
                        | PhiCTypeDecl::Int32
                        | PhiCTypeDecl::Int64,
                    ) => {
                        let value = thread.builder.ins().icmp(
                            IntCC::SignedLessThan,
                            left.value,
                            right.value,
                        );
                        register.push(PhiCValue::new(left.type_decl, value));
                    }
                    _ => {}
                }
            }
            PhiCInstruction::Lte(register) => {
                let register = thread
                    .registers
                    .get_mut(register)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let left = register.pop()?;
                let right = register.pop()?;
                match (left.type_decl.clone(), right.type_decl) {
                    (
                        PhiCTypeDecl::Float32 | PhiCTypeDecl::Float64,
                        PhiCTypeDecl::Float32 | PhiCTypeDecl::Float64,
                    ) => {
                        let value = thread.builder.ins().fcmp(
                            FloatCC::LessThanOrEqual,
                            left.value,
                            right.value,
                        );
                        register.push(PhiCValue::new(PhiCTypeDecl::Bool, value));
                    }
                    (
                        PhiCTypeDecl::Int8
                        | PhiCTypeDecl::Int16
                        | PhiCTypeDecl::Int32
                        | PhiCTypeDecl::Int64,
                        PhiCTypeDecl::Int8
                        | PhiCTypeDecl::Int16
                        | PhiCTypeDecl::Int32
                        | PhiCTypeDecl::Int64,
                    ) => {
                        let value = thread.builder.ins().icmp(
                            IntCC::SignedLessThanOrEqual,
                            left.value,
                            right.value,
                        );
                        register.push(PhiCValue::new(left.type_decl, value));
                    }
                    _ => {}
                }
            }
            PhiCInstruction::Eq(register) => {
                let register = thread
                    .registers
                    .get_mut(register)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let left = register.pop()?;
                let right = register.pop()?;
                match (left.type_decl.clone(), right.type_decl) {
                    (
                        PhiCTypeDecl::Float32 | PhiCTypeDecl::Float64,
                        PhiCTypeDecl::Float32 | PhiCTypeDecl::Float64,
                    ) => {
                        let value =
                            thread
                                .builder
                                .ins()
                                .fcmp(FloatCC::Equal, left.value, right.value);
                        register.push(PhiCValue::new(PhiCTypeDecl::Bool, value));
                    }
                    _ => {
                        let value =
                            thread
                                .builder
                                .ins()
                                .icmp(IntCC::Equal, left.value, right.value);
                        register.push(PhiCValue::new(left.type_decl, value));
                    }
                }
            }
            PhiCInstruction::Neq(register) => {
                let register = thread
                    .registers
                    .get_mut(register)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let left = register.pop()?;
                let right = register.pop()?;
                match (left.type_decl.clone(), right.type_decl) {
                    (
                        PhiCTypeDecl::Float32 | PhiCTypeDecl::Float64,
                        PhiCTypeDecl::Float32 | PhiCTypeDecl::Float64,
                    ) => {
                        let value =
                            thread
                                .builder
                                .ins()
                                .fcmp(FloatCC::NotEqual, left.value, right.value);
                        register.push(PhiCValue::new(PhiCTypeDecl::Bool, value));
                    }
                    _ => {
                        let value =
                            thread
                                .builder
                                .ins()
                                .icmp(IntCC::NotEqual, left.value, right.value);
                        register.push(PhiCValue::new(left.type_decl, value));
                    }
                }
            }
            PhiCInstruction::And(register) => {
                let register = thread
                    .registers
                    .get_mut(register)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let left = register.pop()?;
                let right = register.pop()?;
                let value = thread.builder.ins().band(left.value, right.value);
                register.push(PhiCValue::new(left.type_decl, value));
            }
            PhiCInstruction::Or(register) => {
                let register = thread
                    .registers
                    .get_mut(register)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let left = register.pop()?;
                let right = register.pop()?;
                let value = thread.builder.ins().bor(left.value, right.value);
                register.push(PhiCValue::new(left.type_decl, value));
            }
            PhiCInstruction::Xor(register) => {
                let register = thread
                    .registers
                    .get_mut(register)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let left = register.pop()?;
                let right = register.pop()?;
                let value = thread.builder.ins().bxor(left.value, right.value);
                register.push(PhiCValue::new(left.type_decl, value));
            }
            PhiCInstruction::Shl(register) => {
                let register = thread
                    .registers
                    .get_mut(register)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let left = register.pop()?;
                let right = register.pop()?;
                let value = thread.builder.ins().ishl(left.value, right.value);
                register.push(PhiCValue::new(left.type_decl, value));
            }
            PhiCInstruction::Shr(register) => {
                let register = thread
                    .registers
                    .get_mut(register)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let left = register.pop()?;
                let right = register.pop()?;
                let value = thread.builder.ins().sshr(left.value, right.value);
                register.push(PhiCValue::new(left.type_decl, value));
            }
            PhiCInstruction::Not(register) => {
                let register = thread
                    .registers
                    .get_mut(register)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let left = register.pop()?;
                let value = thread.builder.ins().bnot(left.value);
                register.push(PhiCValue::new(left.type_decl, value));
            }
            PhiCInstruction::Select(register) => {
                let register = thread
                    .registers
                    .get_mut(register)
                    .ok_or(PhiCVMError::InvalidIdentifier)?;
                let condition = register.pop()?;
                let left = register.pop()?;
                let right = register.pop()?;
                let value = thread.builder.ins().select(condition.value, left.value, right.value);
                register.push(PhiCValue::new(left.type_decl, value));
            }
        }
        Ok(())
    }
}
