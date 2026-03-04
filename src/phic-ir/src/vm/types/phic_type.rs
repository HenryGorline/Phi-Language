
use cranelift::prelude::types::{F32, F64, I8, I16, I32, I64};
use crate::vm::types::phic_layout::PhiCIRLayout;

#[derive(Clone,Debug,PartialEq)]
pub enum PhiCIRType<'a>{
    Void,
    Bool,
    Char,
    Float32,
    Float64,
    Int8,
    Int16,
    Int32,
    Int64,

    Ref(Box<PhiCIRType<'a>>,&'a str),
    Ptr(Box<PhiCIRType<'a>>),
    Span(Box<PhiCIRType<'a>>),
    Array(Box<PhiCIRType<'a>>,u32),
    Slice(Box<PhiCIRType<'a>>),
    Class(&'a str)
}
impl <'a>PhiCIRType<'a>{
    pub fn layout(&self) -> PhiCIRLayout<'a>{
        match self {
            PhiCIRType::Void => PhiCIRLayout::Value(I8),
            PhiCIRType::Bool => PhiCIRLayout::Value(I8),
            PhiCIRType::Char => PhiCIRLayout::Value(I16),
            PhiCIRType::Float32 => PhiCIRLayout::Value(F32),
            PhiCIRType::Float64 => PhiCIRLayout::Value(F64),
            PhiCIRType::Int8 => PhiCIRLayout::Value(I8),
            PhiCIRType::Int16 => PhiCIRLayout::Value(I16),
            PhiCIRType::Int32 => PhiCIRLayout::Value(I32),
            PhiCIRType::Int64 => PhiCIRLayout::Value(I64),
            PhiCIRType::Ref(_,_) => PhiCIRLayout::Ref,
            PhiCIRType::Ptr(_) => PhiCIRLayout::Ref,
            PhiCIRType::Span(_) => PhiCIRLayout::Ref,
            PhiCIRType::Array(_,_) => PhiCIRLayout::Ref,
            PhiCIRType::Slice(_) => PhiCIRLayout::Ref,
            PhiCIRType::Class(name) => PhiCIRLayout::Object(name)

        }
    }
    pub fn to_string(&self) -> String {
        match self {
            PhiCIRType::Void => "void".to_string(),
            PhiCIRType::Bool => "bool".to_string(),
            PhiCIRType::Char => "char".to_string(),
            PhiCIRType::Float32 => "float32".to_string(),
            PhiCIRType::Float64 => "float64".to_string(),
            PhiCIRType::Int8 => "int8".to_string(),
            PhiCIRType::Int16 => "int16".to_string(),
            PhiCIRType::Int32 => "int32".to_string(),
            PhiCIRType::Int64 => "int64".to_string(),
            PhiCIRType::Ref(t,_) => format!("ref {}",t.to_string()),
            PhiCIRType::Ptr(t) => format!("&{}",t.to_string()),
            PhiCIRType::Span(t) => format!("[&]{}",t.to_string()),
            PhiCIRType::Array(t,size) => format!("[{};{}]",t.to_string(),size),
            PhiCIRType::Slice(t) => format!("[]{}",t.to_string()),
            PhiCIRType::Class(name) => name.to_string()
        }
    }
    pub fn is(&self, other:&PhiCIRType<'a>) -> bool{
        match (self,other) {
            (PhiCIRType::Array(left, left_index), PhiCIRType::Array(right, right_index)) => left.is(right) && left_index == right_index,
            (PhiCIRType::Slice(left), PhiCIRType::Slice(right)) => left.is(right),
            (PhiCIRType::Ptr(left), PhiCIRType::Ptr(right)) => left.is(right),
            (PhiCIRType::Ref(left, _), PhiCIRType::Ref(right, _)) => left.is(right),
            _ =>{
                self == other
            }
        }
    }
}
