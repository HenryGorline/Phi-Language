use cranelift::prelude::{FunctionBuilder, InstBuilder, types::{I8, I16, I32, I64}};

use crate::{types::{phic_type::PhiCType, phic_value::PhiCValue}, vm::phic_instruction::PhiCInstruction};

pub struct PhiCThread<'a>{
    pub stack: Vec<PhiCValue>,
    pub instructions: Vec<PhiCInstruction>,
    
    pub builder: FunctionBuilder<'a>,
    pub pc: usize
}
impl <'a> PhiCThread<'a> {
    pub fn new(builder: FunctionBuilder<'a>) -> PhiCThread<'a> {
        PhiCThread {
            stack: Vec::new(),
            instructions: Vec::new(),
            builder,
            pc: 0
        }
    }
    pub fn compile(&mut self) { 
        while self.pc < self.instructions.len() {
            let instruction = self.instructions[self.pc].clone();
            match instruction {
                PhiCInstruction::LoadBool(b) => {
                    let value = self.builder.ins().iconst(I8, b as i64);
                    self.stack.push(PhiCValue::new(PhiCType::Bool, value));
                }
                PhiCInstruction::LoadChar(c) => {
                    let value = self.builder.ins().iconst(I16, c as i64);
                    self.stack.push(PhiCValue::new(PhiCType::Char, value));
                }
                PhiCInstruction::LoadFloat32(f) => {
                    let value = self.builder.ins().f32const(f);
                    self.stack.push(PhiCValue::new(PhiCType::Float32, value));
                }
                PhiCInstruction::LoadFloat64(f) => {
                    let value = self.builder.ins().f64const(f);
                    self.stack.push(PhiCValue::new(PhiCType::Float64, value));
                }
                PhiCInstruction::LoadInt8(i) => {
                    let value = self.builder.ins().iconst(I8, i as i64);
                    self.stack.push(PhiCValue::new(PhiCType::Int8, value));
                }
                PhiCInstruction::LoadInt16(i) => {
                    let value = self.builder.ins().iconst(I16, i as i64);
                    self.stack.push(PhiCValue::new(PhiCType::Int16, value));
                }
                PhiCInstruction::LoadInt32(i) => {
                    let value = self.builder.ins().iconst(I32, i as i64);
                    self.stack.push(PhiCValue::new(PhiCType::Int32, value));
                }
                PhiCInstruction::LoadInt64(i) => {
                    let value = self.builder.ins().iconst(I64, i as i64);
                    self.stack.push(PhiCValue::new(PhiCType::Int64, value));
                }
                PhiCInstruction::Drop => {
                    if self.stack.last().is_some() {
                        self.stack.pop();
                    }
                }
                PhiCInstruction::Ret => {
                    if let Some(value) = self.stack.pop() {
                        self.builder.ins().return_(&[value.value]);
                    } else {
                        self.builder.ins().return_(&[]);
                    }
                }
            }
            self.pc += 1;
        }
    }
}