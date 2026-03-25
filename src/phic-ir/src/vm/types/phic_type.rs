
use cranelift::prelude::{FunctionBuilder, InstBuilder, types::{F32, F64, I8, I16, I32, I64}};
use crate::vm::{phic_vm_error::PhiCVMError, types::{phic_layout::PhiCIRLayout, phic_value::PhiCIRValue}};
use crate::vm::phic_vm::PhiCVM;

#[derive(Clone,Debug,PartialEq,Hash)]
pub enum PhiCIRType{
    Void,
    Unknown,
    Bool,
    Char,
    Float32,
    Float64,
    Int8,
    Int16,
    Int32,
    Int64,
    Bit8,
    Bit16,
    Bit32,
    Bit64,


    Ref(Box<PhiCIRType>,String),
    Ptr(Box<PhiCIRType>),
    Span(Box<PhiCIRType>),
    Array(Box<PhiCIRType>,u32),
    Slice(Box<PhiCIRType>),
    Class(String),
    Interface(String)
}
impl PhiCIRType{
    pub fn layout(&self) -> PhiCIRLayout{
        match self {
            PhiCIRType::Void => PhiCIRLayout::Value(I8),
            PhiCIRType::Unknown => PhiCIRLayout::Ref,
            PhiCIRType::Bool => PhiCIRLayout::Value(I8),
            PhiCIRType::Char => PhiCIRLayout::Value(I16),
            PhiCIRType::Float32 => PhiCIRLayout::Value(F32),
            PhiCIRType::Float64 => PhiCIRLayout::Value(F64),
            PhiCIRType::Int8 => PhiCIRLayout::Value(I8),
            PhiCIRType::Int16 => PhiCIRLayout::Value(I16),
            PhiCIRType::Int32 => PhiCIRLayout::Value(I32),
            PhiCIRType::Int64 => PhiCIRLayout::Value(I64),
            PhiCIRType::Bit8 => PhiCIRLayout::Value(I8),
            PhiCIRType::Bit16 => PhiCIRLayout::Value(I16),
            PhiCIRType::Bit32 => PhiCIRLayout::Value(I32),
            PhiCIRType::Bit64 => PhiCIRLayout::Value(I64),
            PhiCIRType::Ref(_,_) => PhiCIRLayout::Ref,
            PhiCIRType::Ptr(_) => PhiCIRLayout::Ref,
            PhiCIRType::Span(_) => PhiCIRLayout::Ref,
            PhiCIRType::Array(_,_) => PhiCIRLayout::Ref,
            PhiCIRType::Slice(_) => PhiCIRLayout::Ref,
            PhiCIRType::Class(name) => PhiCIRLayout::Object(name.clone()),
            PhiCIRType::Interface(name) => PhiCIRLayout::Object(name.clone()),


        }
    }
    pub fn to_string(&self) -> String {
        match self {
            PhiCIRType::Void => "void".to_string(),
            PhiCIRType::Unknown => "unknown".to_string(),
            PhiCIRType::Bool => "bool".to_string(),
            PhiCIRType::Char => "char".to_string(),
            PhiCIRType::Float32 => "float32".to_string(),
            PhiCIRType::Float64 => "float64".to_string(),
            PhiCIRType::Int8 => "int8".to_string(),
            PhiCIRType::Int16 => "int16".to_string(),
            PhiCIRType::Int32 => "int32".to_string(),
            PhiCIRType::Int64 => "int64".to_string(),
            PhiCIRType::Bit8 => "bit8".to_string(),
            PhiCIRType::Bit16 => "bit16".to_string(),
            PhiCIRType::Bit32 => "bit32".to_string(),
            PhiCIRType::Bit64 => "bit64".to_string(),
            PhiCIRType::Ref(t,_) => format!("ref {}",t.to_string()),
            PhiCIRType::Ptr(t) => format!("&{}",t.to_string()),
            PhiCIRType::Span(t) => format!("[&]{}",t.to_string()),
            PhiCIRType::Array(t,size) => format!("[{};{}]",t.to_string(),size),
            PhiCIRType::Slice(t) => format!("[]{}",t.to_string()),
            PhiCIRType::Class(name) => name.to_string(),
            PhiCIRType::Interface(name) => format!("interface {}",name),
        }
    }
    
    pub fn is(&self,vm:&PhiCVM, other:&PhiCIRType) -> Result<bool,PhiCVMError>{
        match (self,other) {
            (PhiCIRType::Unknown,_) => Ok(true),
            (PhiCIRType::Array(left, left_index), PhiCIRType::Array(right, right_index)) => Ok(left.is(vm, right)? && left_index == right_index),
            (PhiCIRType::Slice(left), PhiCIRType::Slice(right)) => left.is(vm,right),
            (PhiCIRType::Ptr(left), PhiCIRType::Ptr(right)) => left.is(vm,right),
            (PhiCIRType::Ref(left, _), PhiCIRType::Ref(right, _)) => left.is(vm,right),
            (PhiCIRType::Interface(interface_name), PhiCIRType::Class(class_name)) => vm.class_implements_interface(class_name, interface_name),
            (PhiCIRType::Class(class_name), PhiCIRType::Interface(interface_name)) => vm.class_implements_interface(class_name, interface_name),
            (PhiCIRType::Interface(left), PhiCIRType::Interface(right)) => Ok(left == right),
            _ =>{
                Ok(self == other)
            }
        }
    }
    pub fn is_int(&self) -> bool{
        match self {
            PhiCIRType::Int8 => true,
            PhiCIRType::Int16 => true,
            PhiCIRType::Int32 => true,
            PhiCIRType::Int64 => true,
            _ => false
        }
    }
    pub fn is_float(&self) -> bool{
        match self {
            PhiCIRType::Float32 => true,
            PhiCIRType::Float64 => true,
            _ => false
        }
    }
    pub fn is_bit(&self) -> bool{
        match self {
            PhiCIRType::Bit8 => true,
            PhiCIRType::Bit16 => true,
            PhiCIRType::Bit32 => true,
            PhiCIRType::Bit64 => true,
            _ => false
        }
    }
    pub fn is_interface(&self) -> bool{
        match self {
            PhiCIRType::Interface(_) => true,
            _ => false
        }
    }
    pub fn is_class(&self) -> bool{
        match self {
            PhiCIRType::Class(_) => true,
            _ => false
        }
    }
    pub fn cast(&self, vm:&PhiCVM,mut input_value:PhiCIRValue,builder:&mut FunctionBuilder) -> Result<PhiCIRValue,PhiCVMError>{
        if self.is_int()&&input_value.type_decl.is_int(){
            let raw = self.layout().raw();
            let other_raw = input_value.type_decl.layout().raw();
            if raw.bytes() > other_raw.bytes(){
                let value = builder.ins().sextend(raw, input_value.value);
                return Ok(PhiCIRValue::new(self.clone(), value))
            }
            if other_raw.bytes() > raw.bytes(){
                let value = builder.ins().ireduce(raw, input_value.value);
                input_value.type_decl = self.clone();
                input_value.value = value;
                return Ok(input_value.clone())
            }
            else {
                return Ok(input_value.clone())
            }
        }
        else if self.is_float() && input_value.type_decl.is_float(){
            let raw = self.layout().raw();
            let other_raw = input_value.type_decl.layout().raw();
            if raw.bytes() > other_raw.bytes(){
                let value = builder.ins().fpromote(raw, input_value.value);
                return Ok(PhiCIRValue::new(self.clone(), value))
            }
            if other_raw.bytes() > raw.bytes(){
                let value = builder.ins().fdemote(raw, input_value.value);
                input_value.type_decl = self.clone();
                input_value.value = value;
                return Ok(input_value.clone())
            }
            else {
                return Ok(input_value.clone())
            }
        }
        if self.is_bit()&&input_value.type_decl.is_bit(){
            let raw = self.layout().raw();
            let other_raw = input_value.type_decl.layout().raw();
            if raw.bytes() > other_raw.bytes(){
                let value = builder.ins().uextend(raw, input_value.value);
                return Ok(PhiCIRValue::new(self.clone(), value))
            }
            if other_raw.bytes() > raw.bytes(){
                let value = builder.ins().ireduce(raw, input_value.value);
                input_value.type_decl = self.clone();
                input_value.value = value;
                return Ok(input_value.clone())
            }
            else {
                return Ok(input_value.clone())
            }
        }
        else if self.is(vm,&input_value.type_decl)?{
            if self.is_interface() && input_value.type_decl.is_class() {
                return Ok(PhiCIRValue::new(self.clone(), input_value.value))
            }
            return Ok(input_value.clone())
        }
        else{
            return Err(PhiCVMError::TypeError(format!("Cannot cast {} to {}",input_value.type_decl.to_string(),self.to_string())))
        }

    }
}
